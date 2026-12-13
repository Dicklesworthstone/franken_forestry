use super::*;
use fforest_growth::inventory::measurements::CruiseTally;
use fforest_growth::state::{Design, StandMeta};

fn tally(diameter: &str, height: bool) -> Value {
    let mut tree = vec![
        ("species", Value::Int(131)),
        ("dbh_in", Value::str(diameter)),
    ];
    if height {
        tree.push(("ht_ft", Value::str("58")));
    }
    // One skipped point, a visited empty plot, and a visited plot with two trees.
    Value::Array(vec![
        Value::Null,
        Value::Array(vec![]),
        Value::Array(vec![obj(tree); 2]),
    ])
}

fn plot(design: Design, rows: &Value) -> Value {
    Evidence::CruisePlot {
        design,
        tally: CruiseTally::from_value(rows)
            .unwrap()
            .content_digest()
            .unwrap(),
    }
    .to_value()
}

fn document(cut: &Value, year: i32, record: &Value, rows: &Value) -> Value {
    let Value::Object(mut fields) = fixture::stand(cut, "natural-pine", 99.0, 2) else {
        unreachable!()
    };
    fields.retain(|(k, _)| k != "trees");
    let meta = &mut fields.iter_mut().find(|(k, _)| k == "meta").unwrap().1;
    let mut m = StandMeta::from_value(meta).unwrap();
    m.at = ForestTime::from_civil(CivilDate::new(year, 1, 1).unwrap(), 0).unwrap();
    *meta = m.to_value();
    fields.push((
        "cruise".into(),
        obj([
            ("cohort_year", Value::Int(2011)),
            ("record", record.clone()),
            ("tally", rows.clone()),
        ]),
    ));
    obj(fields)
}

fn records(result: &Value) -> &[Value] {
    result
        .get("payload")
        .unwrap()
        .get("appended_records")
        .unwrap()
        .as_array()
        .unwrap()
}

fn measured(result: &Value) -> &Value {
    &result
        .get("payload")
        .unwrap()
        .get("target")
        .unwrap()
        .get("stands")
        .unwrap()
        .as_array()
        .unwrap()[0]
}

fn quantity(stand: &Value, index: usize) -> f64 {
    f64::from_value(
        stand.get("measurements").unwrap().as_array().unwrap()[index]
            .get("value")
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn process_cruise_supplies_the_opening_and_replays_after_correction() {
    let dir = TestDir::new("cruise");
    setup_store(&dir);
    let forest = dir.path().join("forest");
    let stand = forest.join("stands/S1.json");
    let save = |doc: &Value| fs::write(&stand, canonical::encode(doc).unwrap()).unwrap();
    let append = |prior: &Value, events: Value, t: &str| {
        let file = dir.path().join("cruise.json");
        fs::write(&file, canonical::encode(&events).unwrap()).unwrap();
        successful(process_at(
            &dir,
            &[
                "inventory",
                "assimilate",
                "--cut",
                prior.get("evidence_cut").unwrap().as_str().unwrap(),
                "--evidence",
                file.to_str().unwrap(),
            ],
            SIM_WORLD,
            t,
        ))
    };
    let show = || {
        process(
            &dir,
            &[
                "inventory",
                "show",
                "--stand",
                "S1",
                "--quantity",
                "tpa,ba,vol",
                "--support",
                "stand",
            ],
            SIM_WORLD,
        )
    };
    let start = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225599000000"],
        SIM_WORLD,
    ));
    let fixed = |points| Design::Cruise {
        plot_ac: Some(0.0625),
        prism_baf: None,
        points,
    };
    let small = tally("10", true);
    let missing = tally("10", false);
    let first = append(
        &start,
        Value::Array(vec![
            plot(fixed(3), &small),
            plot(fixed(2), &small),
            plot(fixed(3), &missing),
            Evidence::Disturbance {
                event: EventRef(Digest32([51; 32])),
            }
            .to_value(),
        ]),
        "1767225600000000",
    );
    let cut = first.get("evidence_cut").unwrap();
    let ids = records(&first);
    let original = document(cut, 2026, &ids[0], &small);
    save(&original);
    let initial = successful(show());
    let s = measured(&initial);
    assert_eq!(quantity(s, 0), 16.0);
    assert!((quantity(s, 1) - 16.0 * 100.0 * std::f64::consts::PI / 576.0).abs() < 1e-5);
    let provenance = s.get("cruise").unwrap();
    assert_eq!(provenance.get("record"), Some(&ids[0]));
    assert_eq!(provenance.get("visited_points"), Some(&Value::Int(2)));
    assert_eq!(provenance.get("measured_trees"), Some(&Value::Int(2)));
    let spec = fixture::unthinned_regime();
    let regime = stage_regime(&dir, &spec);
    let file = dir.path().join("unthinned.json");
    fs::write(&file, encode_spec(&spec).unwrap()).unwrap();
    fs::write(
        forest.join("cards.json"),
        canonical::encode(&Value::Array(vec![
            sample_thin_card_envelope("natural-pine").to_value(),
        ]))
        .unwrap(),
    )
    .unwrap();
    let project = |id: &Value| {
        process(
            &dir,
            &[
                "growth",
                "project",
                "--stand",
                "S1",
                "--cut",
                id.as_str().unwrap(),
                "--regime",
                &regime,
                "--currency",
                "cubic",
                "--horizon",
                "2y",
            ],
            SIM_WORLD,
        )
    };
    let growth = successful(project(cut));
    let p = growth.get("payload").unwrap();
    verify_production(p);
    let production = p.get("production").unwrap();
    assert_eq!(production.get("cruise"), Some(provenance));
    assert_eq!(production.get("opening"), Some(&quantity(s, 2).to_value()));
    let saved = successful(process(
        &dir,
        &[
            "regime",
            "compile",
            "--stand",
            "S1",
            "--cut",
            cut.as_str().unwrap(),
            "--spec",
            file.to_str().unwrap(),
        ],
        SIM_WORLD,
    ));
    let c = saved.get("payload").unwrap();
    assert_eq!(c.get("production"), Some(production));
    let column = c.get("column_id").unwrap().as_str().unwrap();

    let larger = tally("14", true);
    let prism = Design::Cruise {
        plot_ac: None,
        prism_baf: Some(20.0),
        points: 3,
    };
    let second = append(
        &first,
        obj([
            ("kind", Value::str("Supersede")),
            ("replacement", plot(prism, &larger)),
            ("supersedes", ids[0].clone()),
        ]),
        "1798761600000000",
    );
    let next_cut = second.get("evidence_cut").unwrap();
    let replacement = &records(&second)[0];
    save(&document(next_cut, 2027, replacement, &larger));
    let updated = successful(show());
    let after = measured(&updated);
    assert!((quantity(after, 1) - 20.0).abs() < 1e-5);
    let revised = successful(project(next_cut));
    let changed = revised.get("payload").unwrap().get("production").unwrap();
    assert_eq!(changed.get("opening"), Some(&quantity(after, 2).to_value()));
    assert_ne!(changed.get("opening"), production.get("opening"));
    assert_ne!(changed.get("standing"), production.get("standing"));
    eprintln!(
        "Cruise opening, trees/ac, ft2/ac, ft3/ac. Fixed {:?}, prism {:?}",
        [quantity(s, 0), quantity(s, 1), quantity(s, 2)],
        [quantity(after, 0), quantity(after, 1), quantity(after, 2)]
    );
    let mut both = original.clone();
    if let Value::Object(fields) = &mut both {
        fields.push((
            "trees".into(),
            fixture::stand(cut, "natural-pine", 99.0, 2)
                .get("trees")
                .unwrap()
                .clone(),
        ));
        fields.sort_by(|a, b| a.0.cmp(&b.0));
    }
    for (doc, id) in [
        (document(cut, 2026, &ids[0], &larger), cut),
        (document(cut, 2026, &ids[1], &small), cut),
        (document(cut, 2026, &ids[2], &missing), cut),
        (document(cut, 2026, &ids[3], &small), cut),
        (document(cut, 2026, replacement, &larger), cut),
        (document(next_cut, 2027, &ids[0], &small), next_cut),
        (both, cut),
    ] {
        save(&doc);
        let before = store_contents(dir.path());
        assert_refusal(&show(), 218, 8);
        assert_refusal(&project(id), 218, 8);
        assert_eq!(store_contents(dir.path()), before);
    }
    let cold = successful(process(&dir, &["regime", "explain", column], SIM_WORLD));
    assert_eq!(
        cold.get("payload").unwrap().get("production"),
        Some(production)
    );
    save(&original);
    assert_eq!(successful(show()), initial);
    assert_eq!(successful(project(cut)), growth);
}
