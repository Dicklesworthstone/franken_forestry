//! Challenge the record boundary while keeping the selected issue hashes,
//! coarse decision and forest support fixed.
use super::*;

fn read(ev: &GateWedge01Evaluation) -> Value {
    let bytes = &ev.measurements_p8;
    check_counts_only_hygiene(bytes).unwrap();
    assert_eq!(
        ev.measurements_digest,
        Digest32::derive(FMT_GATEREC_DOMAIN, bytes)
    );
    let v = canonical::decode(bytes).unwrap();
    assert_eq!(&canonical::encode(&v).unwrap(), bytes);
    v
}

fn changed(a: &GateWedge01Input, b: &GateWedge01Input) {
    let first = evaluate_gate_wedge_01(a).unwrap();
    let second = evaluate_gate_wedge_01(b).unwrap();
    assert_eq!(first.scope_doc, second.scope_doc);
    assert_eq!(first.verdict, second.verdict);
    assert_ne!(first.measurements_digest, second.measurements_digest);
    assert!(read(&first) != read(&second));
}

#[test]
fn counts_archive_and_nonobservable_cells_change_the_measurement() {
    let initial = base_input(20, 200);
    for (r, e, n, archived) in [
        (39, 61, 0, true),
        (4, 6, 0, true),
        (40, 59, 1, true),
        (40, 60, 0, false),
    ] {
        let mut input = initial.clone();
        input.ttpt_issues[0].status = TtptIssueStatus::Observed {
            share: TtptRedactedShare::new(r, e, n),
            archived,
        };
        changed(&initial, &input);
    }
}

#[test]
fn four_cell_tables_replay_the_decision_from_the_recorded_counts() {
    // Pair each four-cell observation with an issue already over half.
    // This makes a change from 2 to 3 suppressed cells decisive.
    let mut input = base_input(20, 200);
    input.ttpt_issues[1].status = TtptIssueStatus::Observed {
        share: TtptRedactedShare::new(3, 1, 0),
        archived: false,
    };
    let mut cases = [0; 3];
    let mut by_counts = BTreeMap::new();
    for mut pattern in 0..81 {
        let mut cells = Vec::new();
        let mut expected = [0u64; 3];
        for _ in 0..4 {
            let state = pattern % 3;
            pattern /= 3;
            expected[state] += 1;
            let (raw, class) = [
                ("*", TtptCellClass::Redacted),
                ("27.83", TtptCellClass::Emitted),
                ("N/A", TtptCellClass::NotObservable),
            ][state];
            cells.push(TtptCellRow {
                in_registered_product_region: true,
                raw_token: raw.into(),
                class,
                coerced_to_zero: false,
            });
        }
        input.ttpt_issues[0].status = TtptIssueStatus::Observed {
            share: compute_ttpt_issue_share(&cells, &["*"]).unwrap(),
            archived: true,
        };
        let ev = evaluate_gate_wedge_01(&input).unwrap();
        let doc = read(&ev);
        let row = &doc.get("ttpt_evidence").unwrap().as_array().unwrap()[0];
        let [r, e, n] = ["redacted_qty", "emitted_qty", "not_observable_qty"]
            .map(|key| u64::from_value(row.get(key).unwrap()).unwrap());
        assert_eq!([r, e, n], expected);
        assert_eq!(r + e + n, 4);
        assert_eq!(row.get("denominator"), Some(&4u128.to_value()));
        assert!(
            !std::str::from_utf8(&ev.measurements_p8)
                .unwrap()
                .contains("27.83")
        );
        assert_eq!(
            ev.verdict,
            if r > e + n {
                Verdict::Fail
            } else {
                Verdict::Pass
            }
        );
        cases[match r {
            0 | 1 => 0,
            2 => 1,
            _ => 2,
        }] += 1;
        if let Some(prior) = by_counts.insert(expected, ev.measurements_digest) {
            assert_eq!(prior, ev.measurements_digest);
        }
    }
    assert_eq!(cases, [48, 24, 9]);
    assert_eq!(by_counts.len(), 15);
    assert_eq!(by_counts.values().collect::<BTreeSet<_>>().len(), 15);
}

#[test]
fn pending_positions_change_the_record_without_creating_a_pin() {
    let mut a = base_input(20, 200);
    a.ttpt_issues[0].status = TtptIssueStatus::Pending268;
    omit_unavailable_fixtures(&mut a);
    let mut b = a.clone();
    b.ttpt_issues.insert(
        0,
        TtptIssue {
            issue_id: "2025-11".into(),
            status: TtptIssueStatus::Pending268,
        },
    );
    changed(&a, &b);
    let result = evaluate_gate_wedge_01(&b).unwrap();
    let doc = read(&result);
    let rows = doc.get("ttpt_evidence").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (row, id) in rows[..2].iter().zip(["2025-11", "2026-01"]) {
        assert_eq!(row.get("issue_id"), Some(&Value::str(id)));
        assert_eq!(row.get("status"), Some(&Value::str("Pending268")));
        assert_eq!(row.as_object().unwrap().len(), 2);
    }
    assert_eq!(result.scope_doc.ttpt_issues.len(), 1);
}

#[test]
fn exact_support_survives_a_denominator_larger_than_u64_and_zero_cells() {
    let mut input = base_input(20, 200);
    for (issue, s) in input.ttpt_issues.iter_mut().zip([
        TtptRedactedShare::new(u64::MAX, u64::MAX - 1, 1),
        TtptRedactedShare::new(0, 0, 0),
    ]) {
        issue.status = TtptIssueStatus::Observed {
            share: s,
            archived: true,
        };
    }
    let ev = evaluate_gate_wedge_01(&input).unwrap();
    assert_eq!(ev.verdict, Verdict::Pass);
    let doc = read(&ev);
    let rows = doc.get("ttpt_evidence").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, issue) in rows.iter().zip(&input.ttpt_issues) {
        let TtptIssueStatus::Observed { share, .. } = issue.status else {
            unreachable!()
        };
        assert_eq!(row.get("status"), Some(&Value::str("Observed")));
        assert_eq!(row.get("issue_id"), Some(&issue.issue_id.to_value()));
        assert_eq!(row.get("archived"), Some(&Value::Bool(true)));
        assert_eq!(
            row.get("redacted_qty"),
            Some(&share.redacted_qty.to_value())
        );
        assert_eq!(row.get("emitted_qty"), Some(&share.emitted_qty.to_value()));
        assert_eq!(
            row.get("not_observable_qty"),
            Some(&share.not_observable_qty.to_value())
        );
        assert_eq!(
            u128::from_value(row.get("denominator").unwrap()).unwrap(),
            share.denominator()
        );
    }
    assert_eq!(
        rows[0].get("sha256"),
        Some(&input.ttpt_issue_digests[0].1.to_value())
    );
    assert_eq!(
        rows[1].get("sha256"),
        Some(&input.ttpt_issue_digests[1].1.to_value())
    );
}

fn suspended(release: &str) -> GateWedge01Input {
    let mut input = base_input(20, 200);
    let notice = notice_snapshot("tamu.ttpt", release, b"suspension text stays out");
    input.snapshot_pins[1] = price_pin(release, notice.sha256());
    input.ttpt_issue_digests[1].1 = notice.sha256();
    input.ttpt_issues[1].status = TtptIssueStatus::Suspended {
        notice_snapshot: Box::new(notice),
    };
    input
}

#[test]
fn suspension_binds_the_notice_identity_and_only_the_selected_frozen_replay() {
    let a = suspended("notice-one");
    let b = suspended("notice-two");
    changed(&a, &b);
    let mut c = a.clone();
    c.frozen_ttpt_snapshot = SnapshotId(Digest32([0x22; 32]));
    changed(&a, &c);
    let ev = evaluate_gate_wedge_01(&a).unwrap();
    assert_eq!(ev.verdict, Verdict::Fail);
    let doc = read(&ev);
    let notice = &doc.get("ttpt_evidence").unwrap().as_array().unwrap()[1];
    let TtptIssueStatus::Suspended { notice_snapshot } = &a.ttpt_issues[1].status else {
        unreachable!()
    };
    assert_eq!(notice.get("status"), Some(&Value::str("Suspended")));
    assert_eq!(notice.get("issue_id"), Some(&Value::str("2026-03")));
    assert_eq!(
        notice.get("notice_release"),
        Some(&Value::str("notice-one"))
    );
    assert_eq!(
        notice.get("notice_snapshot"),
        Some(&notice_snapshot.id().to_value())
    );
    assert_eq!(
        doc.get("frozen_ttpt_snapshot"),
        Some(&a.frozen_ttpt_snapshot.to_value())
    );
    let text = std::str::from_utf8(&ev.measurements_p8).unwrap();
    for forbidden in [
        "suspension text stays out",
        "mirror-role",
        "raw_token",
        "layout_bytes",
        "pdftotext",
    ] {
        assert!(!text.contains(forbidden));
    }
    let live = base_input(20, 200);
    let mut shuffled = live.clone();
    shuffled.snapshot_pins.reverse();
    shuffled.frozen_ttpt_snapshot = c.frozen_ttpt_snapshot;
    assert_eq!(
        evaluate_gate_wedge_01(&live).unwrap().measurements_p8,
        evaluate_gate_wedge_01(&shuffled).unwrap().measurements_p8
    );
}

#[test]
fn missing_snapshot_identities_do_not_substitute_for_missing_evidence() {
    let mut a = base_input(20, 200);
    a.snapshot_pins[0] = price_pin("2026-01", Sha256::default());
    a.ttpt_issue_digests[0].1 = Sha256::default();
    assert_eq!(evaluate_gate_wedge_01(&a).unwrap_err().code(), REF_258);
    let mut b = suspended("notice");
    b.frozen_ttpt_snapshot = SnapshotId(Digest32::default());
    assert_eq!(evaluate_gate_wedge_01(&b).unwrap_err().code(), REF_258);
}

#[test]
fn pending_release_names_cannot_carry_control_or_coordinate_fields() {
    let mut a = base_input(20, 200);
    a.ttpt_issues[0].status = TtptIssueStatus::Pending268;
    omit_unavailable_fixtures(&mut a);
    for (id, err) in [
        ("2026\n01", REF_218),
        ("LAT", REF_252),
        ("prev_tre_cn", REF_252),
    ] {
        a.ttpt_issues[0].issue_id = id.to_owned();
        let result = evaluate_gate_wedge_01(&a);
        assert_eq!(result.err().map(|e| e.code()), Some(err));
    }
}

#[test]
fn assessment_binds_checked_wedge_measurements_when_only_a_pin_changes() {
    let input = base_input(19, 200);
    let outcome = |v: &GateWedge01Input| {
        let ev = evaluate_gate_wedge_01(v).unwrap();
        assert_eq!(ev.verdict, Verdict::Fail);
        let artifact = ev.kd01.assessment.unwrap();
        (ev.measurements_digest, artifact)
    };
    let (digest, original) = outcome(&input);
    for i in 0..4 {
        let mut altered = input.clone();
        let replacement = sha256(b"another reviewed capture");
        altered.snapshot_pins[i].expected_sha256 = replacement;
        altered.snapshot_pins[i].observed_sha256 = Some(replacement);
        if i < 2 {
            altered.ttpt_issue_digests[i].1 = replacement;
        }
        let (other, changed) = outcome(&altered);
        assert_ne!(other, digest);
        assert_ne!(changed.assessment.support, original.assessment.support);
        assert_ne!(changed.assessment_digest, original.assessment_digest);
        assert_eq!(
            changed.assessment.disposition,
            original.assessment.disposition
        );
        let support = canonical::decode(&changed.support_p8).unwrap();
        assert_eq!(support.get("wedge_measurements"), Some(&other.to_value()));
    }
    let mut reordered = input;
    reordered.snapshot_pins.reverse();
    assert_eq!(outcome(&reordered), (digest, original));
}
