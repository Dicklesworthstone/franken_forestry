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

fn fixed(points: u16) -> Design {
    Design::Cruise {
        plot_ac: Some(0.0625),
        prism_baf: None,
        points,
    }
}

fn append(dir: &TestDir, prior: &Value, events: Value, t: &str) -> Value {
    let file = dir.path().join("cruise.json");
    fs::write(&file, canonical::encode(&events).unwrap()).unwrap();
    successful(process_at(
        dir,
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
    let small = tally("10", true);
    let missing = tally("10", false);
    let skipped = Value::Array(vec![Value::Null; 3]);
    let first = append(
        &dir,
        &start,
        Value::Array(vec![
            plot(fixed(3), &small),
            plot(fixed(2), &small),
            plot(fixed(3), &missing),
            Evidence::Disturbance {
                event: EventRef(Digest32([51; 32])),
            }
            .to_value(),
            plot(fixed(3), &skipped),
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
    let project_in = |id: &Value, spec: &str, currency: &str| {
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
                spec,
                "--currency",
                currency,
                "--horizon",
                "2y",
            ],
            SIM_WORLD,
        )
    };
    let project = |id: &Value| project_in(id, &regime, "cubic");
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

    // A stand without a hand-written tree list must use the measured
    // species for conversion-card support.
    let mut pinned = original.clone();
    fixture::supply_conversions(dir.path(), &mut pinned).unwrap();
    save(&pinned);
    let tons = fixture::in_currency(
        spec,
        fforest_growth::inventory::contrast::PhysicalCurrency::GreenTons,
    );
    let result = successful(project_in(cut, &stage_regime(&dir, &tons), "tons"));
    let converted = result.get("payload").unwrap().get("production").unwrap();
    assert_eq!(converted.get("cruise"), Some(provenance));
    assert_eq!(converted.get("opening"), production.get("opening"));
    assert_eq!(
        converted.get("converted").unwrap().get("unit"),
        Some(&Value::str("green short ton/ac"))
    );

    let larger = tally("14", true);
    let prism = Design::Cruise {
        plot_ac: None,
        prism_baf: Some(20.0),
        points: 3,
    };
    let second = append(
        &dir,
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
    assert!((quantity(after, 0) - 20.0 * 576.0 / (196.0 * std::f64::consts::PI)).abs() < 1e-5);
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
    let mut future = original.clone();
    if let Value::Object(fields) = &mut future {
        let Value::Object(source) = &mut fields.iter_mut().find(|(k, _)| k == "cruise").unwrap().1
        else {
            unreachable!()
        };
        source
            .iter_mut()
            .find(|(k, _)| k == "cohort_year")
            .unwrap()
            .1 = Value::Int(2027);
    }
    for (doc, id) in [
        (document(cut, 2026, &ids[0], &larger), cut),
        (document(cut, 2026, &ids[1], &small), cut),
        (document(cut, 2026, &ids[2], &missing), cut),
        (document(cut, 2026, &ids[3], &small), cut),
        (document(cut, 2026, &ids[4], &skipped), cut),
        (document(cut, 2026, replacement, &larger), cut),
        (document(next_cut, 2027, &ids[0], &small), next_cut),
        (both, cut),
        (future, cut),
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

#[test]
fn process_cruise_ownership_checks_each_assignment_at_the_later_boundary() {
    let dir = TestDir::new("cruise-ownership");
    setup_store(&dir);
    let boundary = |time| {
        successful(process(
            &dir,
            &["inventory", "cut", "--as-of", time],
            SIM_WORLD,
        ))
    };
    let rows = tally("10", true);
    let empty = Value::Array(vec![Value::Array(vec![])]);
    let observation = plot(fixed(3), &rows);
    eprintln!(
        "Cruise evidence {}",
        String::from_utf8(canonical::encode(&observation).unwrap()).unwrap()
    );
    let batch = append(
        &dir,
        &boundary("1767000000000000"),
        Value::Array(vec![observation, plot(fixed(1), &empty)]),
        "1767100000000000",
    );
    let ids = records(&batch);
    let opening = boundary("2026-01-01T00:00:00Z");
    let cut = opening.get("evidence_cut").unwrap();
    assert_ne!(batch.get("evidence_cut"), Some(cut));
    let write = |stand: &str, id: &Value, points: &Value| {
        let Value::Object(mut fields) = document(cut, 2026, id, points) else {
            unreachable!()
        };
        let meta = &mut fields.iter_mut().find(|(k, _)| k == "meta").unwrap().1;
        let mut m = StandMeta::from_value(meta).unwrap();
        m.stand = StandId::new(stand).unwrap();
        *meta = m.to_value();
        fs::write(
            dir.path().join(format!("forest/stands/{stand}.json")),
            canonical::encode(&obj(fields)).unwrap(),
        )
        .unwrap();
    };
    let show = || {
        process(
            &dir,
            &[
                "inventory",
                "show",
                "--ownership",
                "--quantity",
                "tpa",
                "--support",
                "ownership",
            ],
            SIM_WORLD,
        )
    };
    write("S1", &ids[0], &rows);
    write("S2", &ids[0], &rows);
    let before = store_contents(dir.path());
    assert_refusal(&show(), 218, 8);
    assert_eq!(store_contents(dir.path()), before);
    write("S2", &ids[1], &empty);
    let report = successful(show());
    let stands = report
        .get("payload")
        .unwrap()
        .get("target")
        .unwrap()
        .get("stands")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(stands.len(), 2);
    assert_eq!(quantity(&stands[0], 0), 16.0);
    assert_eq!(quantity(&stands[1], 0), 0.0);
    assert_eq!(
        stands[1].get("cruise").unwrap().get("visited_points"),
        Some(&Value::Int(1))
    );
}
