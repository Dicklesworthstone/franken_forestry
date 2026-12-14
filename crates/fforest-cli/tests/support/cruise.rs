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

fn measured_plot(design: Design, rows: &Value) -> Value {
    obj([(
        "CruisePlot",
        obj([("design", design.to_value()), ("tally", rows.clone())]),
    )])
}

#[test]
fn process_inline_cruise_preserves_the_digest_only_record_and_cut() {
    let dir = TestDir::new("inline-cruise");
    setup_store(&dir);
    let prior = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225599000000"],
        SIM_WORLD,
    ));
    let file = dir.path().join("input.json");
    let run = |item: Value, preview: bool| {
        fs::write(&file, canonical::encode(&item).unwrap()).unwrap();
        let before = store_contents(dir.path());
        let mut args = vec![
            "inventory",
            "assimilate",
            "--cut",
            prior.get("evidence_cut").unwrap().as_str().unwrap(),
            "--evidence",
            file.to_str().unwrap(),
        ];
        if preview {
            args.push("--dry-run");
        }
        let out = process_at(&dir, &args, SIM_WORLD, "1767225600000000");
        if preview || out.exit != 0 {
            assert_eq!(store_contents(dir.path()), before);
        }
        assert_eq!(out.exit, 0, "{}", String::from_utf8_lossy(&out.stdout));
        successful(out)
    };
    let rows = tally("10", true);
    let expected = run(plot(fixed(3), &rows), true);
    let input = measured_plot(fixed(3), &rows);
    let preview = run(input.clone(), true);
    assert_eq!(preview, expected);
    let committed = run(input, false);
    assert_eq!(records(&committed), records(&preview));
    assert_eq!(committed.get("evidence_cut"), preview.get("evidence_cut"));
    let digest = CruiseTally::from_value(&rows)
        .unwrap()
        .content_digest()
        .unwrap();
    let saved = dir
        .path()
        .join(format!("forest/tallies/{}.json", digest.0.to_hex()));
    assert_eq!(fs::read(saved).unwrap(), canonical::encode(&rows).unwrap());
    eprintln!(
        "Measured tally {} record {:?} cut {:?}",
        digest.0.to_hex(),
        records(&committed)[0],
        committed.get("evidence_cut")
    );
}

fn retained(cut: &Value, year: i32, record: &Value) -> Value {
    let Value::Object(mut fields) = document(cut, year, record, &Value::Null) else {
        unreachable!()
    };
    let (_, Value::Object(source)) = fields.iter_mut().find(|(k, _)| k == "cruise").unwrap() else {
        unreachable!()
    };
    source.retain(|(key, _)| key != "tally");
    obj(fields)
}

#[test]
fn process_retained_cruise_replays_only_the_selected_record() {
    let dir = TestDir::new("retained-cruise");
    setup_store(&dir);
    let forest = dir.path().join("forest");
    let save = |doc: Value| {
        fs::write(
            forest.join("stands/S1.json"),
            canonical::encode(&doc).unwrap(),
        )
        .unwrap()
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
    let rows = tally("10", true);
    let larger = tally("14", true);
    let inline = measured_plot(fixed(3), &rows);
    let first = append(
        &dir,
        &start,
        Value::Array(vec![inline.clone(), plot(fixed(3), &larger), inline]),
        "1767225600000000",
    );
    let cut = first.get("evidence_cut").unwrap();
    let ids = records(&first);
    assert_ne!(ids[0], ids[2]);
    let saved = fs::read_dir(forest.join("tallies"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(saved.len(), 1);
    // The digest-only record has no points on disk yet.
    save(retained(cut, 2026, &ids[1]));
    assert_refusal(&show(), 217, 6);
    save(document(cut, 2026, &ids[1], &larger));
    let explicit = successful(show());
    // An explicit mismatch must not fall back to the retained data.
    save(document(cut, 2026, &ids[0], &larger));
    assert_refusal(&show(), 218, 8);
    save(retained(cut, 2026, &ids[0]));
    let original = successful(show());
    assert_eq!(quantity(measured(&original), 0), 16.0);

    let next = append(
        &dir,
        &first,
        obj([
            ("kind", Value::str("Supersede")),
            ("replacement", measured_plot(fixed(3), &larger)),
            ("supersedes", ids[0].clone()),
        ]),
        "1798761600000000",
    );
    let later = next.get("evidence_cut").unwrap();
    assert_eq!(successful(show()), original);
    save(retained(later, 2027, &ids[0]));
    assert_refusal(&show(), 218, 8);
    save(retained(later, 2027, &ids[2]));
    assert_eq!(
        quantity(measured(&successful(show())), 2),
        quantity(measured(&original), 2)
    );
    save(retained(later, 2027, &records(&next)[0]));
    let revised = successful(show());
    assert_eq!(
        quantity(measured(&revised), 1),
        quantity(measured(&explicit), 1)
    );
    assert!(quantity(measured(&revised), 2) > quantity(measured(&original), 2));

    // Losing one file cannot contaminate a different measurement.
    fs::write(&saved[0], canonical::encode(&larger).unwrap()).unwrap();
    assert_eq!(successful(show()), revised);
    save(retained(cut, 2026, &ids[0]));
    let before = store_contents(dir.path());
    assert_refusal(&show(), 218, 8);
    assert_eq!(store_contents(dir.path()), before);
}

#[test]
fn process_inline_cruise_validates_the_batch_before_writing() {
    let dir = TestDir::new("tally-preflight");
    setup_store(&dir);
    let start = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225599000000"],
        SIM_WORLD,
    ));
    let cut = start.get("evidence_cut").unwrap().as_str().unwrap();
    let file = dir.path().join("batch.json");
    let rows = tally("10", true);
    let check = |bad: Value, preview: bool, code, exit| {
        let batch = Value::Array(vec![measured_plot(fixed(3), &rows), bad]);
        fs::write(&file, canonical::encode(&batch).unwrap()).unwrap();
        let mut args = vec![
            "inventory",
            "assimilate",
            "--cut",
            cut,
            "--evidence",
            file.to_str().unwrap(),
        ];
        if preview {
            args.push("--dry-run");
        }
        let before = store_contents(dir.path());
        assert_refusal(&process(&dir, &args, SIM_WORLD), code, exit);
        assert_eq!(store_contents(dir.path()), before);
    };
    let larger = tally("14", true);
    let mut unsorted = rows.clone();
    if let Value::Array(points) = &mut unsorted
        && let Value::Array(trees) = &mut points[2]
    {
        trees[0] = larger.as_array().unwrap()[2].as_array().unwrap()[0].clone();
    }
    check(measured_plot(fixed(2), &rows), false, 218, 8);
    check(measured_plot(fixed(3), &unsorted), false, 218, 8);
    check(
        measured_plot(
            Design::Cruise {
                plot_ac: None,
                prism_baf: None,
                points: 3,
            },
            &rows,
        ),
        false,
        218,
        8,
    );
    check(
        obj([
            ("kind", Value::str("Supersede")),
            ("replacement", measured_plot(fixed(3), &larger)),
            ("supersedes", Digest32([4; 32]).to_value()),
        ]),
        false,
        217,
        6,
    );

    let bad_id = CruiseTally::from_value(&larger)
        .unwrap()
        .content_digest()
        .unwrap();
    let path = dir.path().join("forest/tallies");
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join(format!("{}.json", bad_id.0.to_hex())), b"[]").unwrap();
    for preview in [true, false] {
        check(measured_plot(fixed(3), &larger), preview, 218, 8);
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
    let observed = s.get("measurements").unwrap().as_array().unwrap()[2]
        .get("by_product")
        .unwrap()
        .as_array()
        .unwrap();
    let compiled = production.get("by_product").unwrap().as_array().unwrap();
    assert_eq!(observed.len(), 6);
    for (read, row) in observed.iter().zip(compiled) {
        assert_eq!(read.get("product"), row.get("product"));
        assert_eq!(read.get("value"), row.get("opening"));
    }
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

// Reassign the 400 m² face in the second cell and reseal the real LB-1
// fixture. Cell areas stay at 900 m² each. Only the stand split changes.
fn split_stands(dir: &TestDir, overlap: bool) {
    use fforest_landbase::{UnitRef, area_bound, decode, encode, load, stand_footprints};
    let forest = dir.path().join("forest");
    let file = forest.join("landbase.lb1");
    let mut lb = decode(&fs::read(&file).unwrap(), None).unwrap();
    let t = &mut lb.tables;
    let s1 = StandId::new("S1").unwrap();
    let s2 = StandId::new("S2").unwrap();
    let atoms = &mut t.atoms[0].atoms;
    let cell = atoms[4].cell;
    assert_eq!(atoms[4].area_cm2, 4_000_000);
    if overlap {
        t.dict_stand.insert(2, vec![s1.clone(), s2.clone()]);
        atoms[5].slots[0] = 3;
    } else {
        atoms[4].slots[0] = 1;
    }
    let area2 = if overlap { 9_000_000 } else { 5_000_000 };
    let mut moved = t
        .coverage
        .iter()
        .find(|c| c.unit == UnitRef::Stand(s1.clone()))
        .unwrap()
        .clone();
    moved.cell = cell;
    moved.area_cm2 = 4_000_000;
    t.coverage.push(moved);
    t.coverage
        .iter_mut()
        .find(|c| c.unit == UnitRef::Stand(s2.clone()))
        .unwrap()
        .area_cm2 = area2;
    for (row, cm2) in t.areas.iter_mut().zip([13_000_000, area2]) {
        row.area.area.mantissa = i128::from(cm2);
        row.area.bound = area_bound(&row.area.area, lb.manifest.tolerances[2]);
    }
    t.footprints.retain(|f| f.atom_keys.len() == 1);
    t.footprints.extend(
        stand_footprints(atoms, &t.dict_stand)
            .into_iter()
            .map(|(_, fp)| fp),
    );
    let sealed = encode(&lb).unwrap();
    load(&sealed.bytes, &sealed.id).unwrap();
    fs::write(file, sealed.bytes).unwrap();
    fs::write(forest.join("landbase_id.txt"), sealed.id.0.to_hex()).unwrap();
}

fn ownership_read(dir: &TestDir) -> Output {
    process(
        dir,
        &[
            "inventory",
            "show",
            "--ownership",
            "--quantity",
            "vol,tpa,ba",
            "--support",
            "ownership",
        ],
        SIM_WORLD,
    )
}

#[test]
fn process_ownership_weights_stands_by_sealed_area() {
    let dir = TestDir::new("ownership");
    setup_store(&dir);
    split_stands(&dir, false);
    let cut_at = |at| {
        successful(process(
            &dir,
            &["inventory", "cut", "--as-of", at],
            SIM_WORLD,
        ))
        .get("evidence_cut")
        .unwrap()
        .clone()
    };
    let cut = cut_at("2026-01-01T00:00:00Z");
    let write = |name: &str, cut: &Value, diameter| {
        let Value::Object(mut fields) = fixture::stand(cut, "loblolly", diameter, 2) else {
            unreachable!()
        };
        let meta = &mut fields.iter_mut().find(|(k, _)| k == "meta").unwrap().1;
        let mut m = StandMeta::from_value(meta).unwrap();
        m.stand = StandId::new(name).unwrap();
        *meta = m.to_value();
        fs::write(
            dir.path().join(format!("forest/stands/{name}.json")),
            canonical::encode(&obj(fields)).unwrap(),
        )
        .unwrap();
    };
    let show = || {
        let before = store_contents(dir.path());
        let report = successful(ownership_read(&dir));
        assert_eq!(store_contents(dir.path()), before);
        assert_eq!(report.get("evidence_cut"), Some(&cut));
        report
            .get("payload")
            .unwrap()
            .get("target")
            .unwrap()
            .clone()
    };
    write("S1", &cut, 10.0);
    let partial = show();
    let coverage = partial
        .get("ownership")
        .expect("missing area coverage on ownership read");
    assert_eq!(coverage.get("complete"), Some(&Value::Bool(false)));
    assert_eq!(
        coverage.get("covered_area_cm2"),
        Some(&Value::Int(13_000_000))
    );
    assert_eq!(
        coverage.get("missing_area_cm2"),
        Some(&Value::Int(5_000_000))
    );
    assert_eq!(coverage.get("measurements"), Some(&Value::Null));
    write("S2", &cut_at("2025-01-01T00:00:00Z"), 14.0);
    assert_refusal(&ownership_read(&dir), 218, 8);
    write("S2", &cut, 14.0);
    let full = show();
    assert_eq!(show(), full);
    let stands = full.get("stands").unwrap().as_array().unwrap();
    let owner = full.get("ownership").unwrap();
    assert_eq!(owner.get("complete"), Some(&Value::Bool(true)));
    assert_eq!(owner.get("covered_area_cm2"), Some(&Value::Int(18_000_000)));
    assert_eq!(owner.get("missing_area_cm2"), Some(&Value::Int(0)));
    assert_eq!(owner.get("gis_bound_cm2"), Some(&Value::Int(3602)));
    let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-10, "{x} != {y}");
    close(
        f64::from_value(owner.get("gis_acres").unwrap()).unwrap(),
        1800.0 / 4046.8564224,
    );
    let totals = owner.get("measurements").unwrap().as_array().unwrap();
    assert_eq!(totals.len(), 3);
    let products = totals[0].get("by_product").unwrap().as_array().unwrap();
    assert_eq!(products.len(), 6);
    for row in products {
        let weighted = match row.get("product").unwrap().as_str().unwrap() {
            "ChipNSaw" => quantity(&stands[0], 0) * 1300.0,
            "Sawlog" => quantity(&stands[1], 0) * 500.0,
            _ => 0.0,
        };
        close(
            f64::from_value(row.get("value").unwrap()).unwrap(),
            weighted / 1800.0,
        );
        close(
            f64::from_value(row.get("total").unwrap()).unwrap(),
            weighted / 4046.8564224,
        );
    }
    assert!(
        totals[1..]
            .iter()
            .all(|row| row.get("by_product").is_none())
    );
    let repeated = successful(process(
        &dir,
        &[
            "inventory",
            "show",
            "--ownership",
            "--quantity",
            "vol,vol",
            "--support",
            "ownership",
        ],
        SIM_WORLD,
    ));
    let mut result = &repeated;
    for key in ["payload", "target", "ownership", "measurements"] {
        result = result.get(key).unwrap();
    }
    assert_eq!(
        result.as_array().unwrap(),
        &[totals[0].clone(), totals[0].clone()]
    );
    for (i, unit) in ["ft3", "trees", "ft2"].into_iter().enumerate() {
        let a = quantity(&stands[0], i);
        let b = quantity(&stands[1], i);
        let weighted = a * 1300.0 + b * 500.0;
        close(quantity(owner, i), weighted / 1800.0);
        close(
            f64::from_value(totals[i].get("total").unwrap()).unwrap(),
            weighted / 4046.8564224,
        );
        assert_eq!(totals[i].get("total_unit"), Some(&Value::str(unit)));
        if i != 1 {
            assert_ne!(quantity(owner, i), (a + b) / 2.0);
        }
    }
    eprintln!(
        "Ownership {}",
        String::from_utf8(canonical::encode(owner).unwrap()).unwrap()
    );
    write("S2", &cut, 12.0);
    let changed = show();
    let changed = changed.get("ownership").unwrap();
    assert!(quantity(changed, 0) < quantity(owner, 0));
    assert_eq!(quantity(changed, 1), quantity(owner, 1));
    assert!(quantity(changed, 2) < quantity(owner, 2));
}

#[test]
fn process_ownership_rejects_shared_faces() {
    let dir = TestDir::new("shared-face");
    setup_store(&dir);
    split_stands(&dir, true);
    let before = store_contents(dir.path());
    assert_refusal(&ownership_read(&dir), 218, 8);
    assert_eq!(store_contents(dir.path()), before);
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
    let owner = report
        .get("payload")
        .unwrap()
        .get("target")
        .unwrap()
        .get("ownership")
        .unwrap();
    assert_eq!(owner.get("complete"), Some(&Value::Bool(true)));
    assert_eq!(quantity(owner, 0), 8.0);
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

#[path = "../../examples/forest_stand/posterior.rs"]
mod posterior;
#[path = "posterior_project.rs"]
mod posterior_project;

fn setup_posterior(dir: &TestDir) -> Value {
    setup_store(dir);
    let prior = successful(process(
        dir,
        &["inventory", "cut", "--as-of", "1767225599000000"],
        SIM_WORLD,
    ));
    append(
        dir,
        &prior,
        Value::Array(vec![posterior::cruise("12"), posterior::cruise("11.875")]),
        "1767225600000000",
    )
}

fn save_prior(dir: &TestDir, doc: &Value) {
    fs::write(
        dir.path().join("forest/stands/S1.json"),
        canonical::encode(doc).unwrap(),
    )
    .unwrap();
}

fn show_prior(dir: &TestDir, quantities: &str) -> Output {
    let before = store_contents(dir.path());
    let out = process(
        dir,
        &[
            "inventory",
            "show",
            "--stand",
            "S1",
            "--support",
            "stand",
            "--quantity",
            quantities,
        ],
        SIM_WORLD,
    );
    assert_eq!(store_contents(dir.path()), before);
    out
}

#[test]
fn process_posterior_weights_product_stock_and_reopens_without_writes() {
    let dir = TestDir::new("posterior-stock");
    let committed = setup_posterior(&dir);
    let cut = committed.get("evidence_cut").unwrap();
    let ids = records(&committed);
    save_prior(&dir, &posterior::document(cut, &ids[0]));
    let first = show_prior(&dir, "tpa,ba,vol");
    assert_eq!(first.stdout, show_prior(&dir, "tpa,ba,vol").stdout);
    let report = successful(first);
    let stand = measured(&report);
    let summary = stand.get("posterior").unwrap();
    assert_eq!(report.get("evidence_cut"), Some(cut));
    assert_ne!(summary.get("observation_cut"), Some(cut));
    assert_eq!(summary.get("record"), Some(&ids[0]));
    assert_eq!(summary.get("resampled_draws"), Some(&Value::Int(0)));
    assert_eq!(
        report.get("realization_set"),
        stand.get("belief").unwrap().get("set")
    );
    assert_eq!(
        report.get("spec_hash"),
        stand.get("belief").unwrap().get("spec")
    );
    let by_draw = report
        .get("ess")
        .unwrap()
        .get("by_draw")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(by_draw.len(), 64);
    assert_eq!(by_draw[0].get("r"), Some(&Value::Int(5)));
    assert_eq!(by_draw[63].get("r"), Some(&Value::Int(131)));

    // Four lists on each side of 12 inches. Counts agree within a draw.
    // Only the Gaussian diameter likelihood changes the product mix.
    let relative = (-0.5 * (0.125_f64 / 0.15).powi(2)).exp();
    let saw = 1. / (1. + relative);
    let basal = |d: f64| std::f64::consts::PI / 576. * d * d;
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} != {b}");
    let number = |v: &Value, key: &str| f64::from_value(v.get(key).unwrap()).unwrap();
    near(
        number(report.get("ess").unwrap(), "mean_before_resampling"),
        4. / (saw * saw + (1. - saw).powi(2)),
    );
    near(quantity(stand, 0), 45.);
    let mean_ba = saw * basal(12.) + (1. - saw) * basal(11.875);
    near(quantity(stand, 1), 45. * mean_ba);
    let factor = 0.42 * (40. * 60. + 50. * 80.) / 2.;
    near(quantity(stand, 2), factor * mean_ba);
    let metrics = stand.get("measurements").unwrap().as_array().unwrap();
    let volume = &metrics[2];
    let band = volume.get("quantiles").unwrap();
    near(number(band, "p05"), basal(11.875) * 40. * 60. * 0.42);
    near(number(band, "p50"), basal(12.) * 40. * 60. * 0.42);
    near(number(band, "p95"), basal(12.) * 50. * 80. * 0.42);
    let products = volume.get("by_product").unwrap().as_array().unwrap();
    assert_eq!(products.len(), 6);
    near(number(&products[0], "value"), factor * basal(12.) * saw);
    near(
        number(&products[1], "value"),
        factor * basal(11.875) * (1. - saw),
    );
    assert!(products[2..].iter().all(|p| number(p, "value") == 0.));
    let partial = successful(show_prior(&dir, "vol,tpa"));
    assert_eq!(
        measured(&partial).get("measurements"),
        Some(&Value::Array(vec![volume.clone(), metrics[0].clone()]))
    );
    eprintln!(
        "Sim stock with 12-inch observation {}",
        String::from_utf8(canonical::encode(stand).unwrap()).unwrap()
    );

    save_prior(&dir, &posterior::document(cut, &ids[1]));
    let other = successful(show_prior(&dir, "vol"));
    assert_eq!(report.get("realization_set"), other.get("realization_set"));
    let changed = measured(&other);
    let info = changed.get("posterior").unwrap();
    assert_ne!(summary.get("observation_cut"), info.get("observation_cut"));
    assert_eq!(summary.get("projection"), info.get("projection"));
    near(
        quantity(changed, 0),
        factor * (saw * basal(11.875) + (1. - saw) * basal(12.)),
    );
    assert!(quantity(changed, 0) < quantity(stand, 2));
}

#[test]
fn process_posterior_accumulates_cruises_and_replays_the_old_selection() {
    let dir = TestDir::new("posterior-pair");
    let first = setup_posterior(&dir);
    let cut = first.get("evidence_cut").unwrap();
    let ids = records(&first);
    save_prior(&dir, &posterior::document(cut, &ids[0]));
    let single = successful(show_prior(&dir, "vol"));
    save_prior(&dir, &posterior::sequence(cut, ids));
    let pair = successful(show_prior(&dir, "vol"));
    assert_eq!(pair.get("evidence_cut"), Some(cut));
    assert_eq!(pair.get("realization_set"), single.get("realization_set"));
    let stand = measured(&pair);
    let summary = stand.get("posterior").unwrap();
    let history = summary.get("observations").unwrap().as_array().unwrap();
    assert_eq!(history.len(), 2);
    for (step, record) in history.iter().zip(ids) {
        assert_eq!(step.get("record"), Some(record));
        assert_eq!(step.get("resampled_draws"), Some(&Value::Int(0)));
    }
    let one = measured(&single).get("posterior").unwrap();
    assert_eq!(
        history[0].get("observation_cut"),
        one.get("observation_cut")
    );
    assert_eq!(
        history[1].get("observation_cut"),
        summary.get("observation_cut")
    );
    assert_ne!(one.get("observation_cut"), summary.get("observation_cut"));
    let ess =
        |i: usize| f64::from_value(history[i].get("mean_before_resampling").unwrap()).unwrap();
    assert!(ess(0) < ess(1));
    assert!((ess(1) - 8.).abs() < 1e-12);
    // Opposing diameter measurements have equal joint likelihood in each list.
    let expected = std::f64::consts::PI / 576. * (12_f64.powi(2) + 11.875_f64.powi(2)) / 2.
        * 0.42
        * (40. * 60. + 50. * 80.)
        / 2.;
    assert!((quantity(stand, 0) - expected).abs() < 1e-9);
    assert!(quantity(measured(&single), 0) > expected);
    eprintln!(
        "Two cruises ESS {} -> {}, ft3/ac {}",
        ess(0),
        ess(1),
        quantity(stand, 0)
    );
    let revised = append(
        &dir,
        &first,
        obj([
            ("kind", Value::str("Supersede")),
            ("replacement", posterior::cruise("11.75")),
            ("supersedes", ids[1].clone()),
        ]),
        "1767225601000000",
    );
    assert_eq!(successful(show_prior(&dir, "vol")), pair);
    let later = revised.get("evidence_cut").unwrap();
    save_prior(&dir, &posterior::sequence(later, ids));
    assert_refusal(&show_prior(&dir, "vol"), 218, 8);
    let revised_ids = [ids[0].clone(), records(&revised)[0].clone()];
    save_prior(&dir, &posterior::sequence(later, &revised_ids));
    let updated = successful(show_prior(&dir, "vol"));
    assert!(quantity(measured(&updated), 0) < expected);
}

#[test]
fn process_posterior_refuses_invalid_sequences_and_never_reports_a_prefix() {
    let dir = TestDir::new("posterior-invalid-pair");
    let first = setup_posterior(&dir);
    let ids = records(&first);
    let later = append(&dir, &first, posterior::cruise("12"), "1767225601000000");
    let cut = later.get("evidence_cut").unwrap();
    let third = &records(&later)[0];
    assert_ne!(&ids[0], third);
    for selection in [
        vec![],
        vec![ids[1].clone(), ids[0].clone()],
        vec![ids[0].clone(), ids[0].clone()],
        vec![ids[0].clone(), third.clone()],
        vec![ids[0].clone(), Digest32([99; 32]).to_value()],
    ] {
        save_prior(&dir, &posterior::sequence(cut, &selection));
        assert_refusal(&show_prior(&dir, "vol"), 218, 8);
    }
    let mut ambiguous = posterior::sequence(cut, ids);
    let Value::Object(fields) = &mut ambiguous else {
        unreachable!()
    };
    let Value::Object(inner) = &mut fields.iter_mut().find(|(k, _)| k == "posterior").unwrap().1
    else {
        unreachable!()
    };
    inner.push(("record".into(), ids[0].clone()));
    save_prior(&dir, &ambiguous);
    assert_refusal(&show_prior(&dir, "vol"), 218, 8);
    // An unselected repeated body does not invalidate the pair.
    save_prior(&dir, &posterior::sequence(cut, ids));
    let valid = successful(show_prior(&dir, "vol"));
    let history = measured(&valid)
        .get("posterior")
        .unwrap()
        .get("observations")
        .unwrap()
        .as_array()
        .unwrap();
    let second =
        fforest_core::ids::TallyRef::from_value(history[1].get("tally_digest").unwrap()).unwrap();
    let path = dir
        .path()
        .join(format!("forest/tallies/{}.json", second.0.to_hex()));
    fs::rename(&path, path.with_extension("absent")).unwrap();
    assert_refusal(&show_prior(&dir, "vol"), 217, 6);
    fs::write(&path, b"[]").unwrap();
    assert_refusal(&show_prior(&dir, "vol"), 218, 8);
    save_prior(&dir, &posterior::sequence(cut, &ids[..1]));
    successful(show_prior(&dir, "vol"));
}

#[test]
fn process_posterior_requires_exact_prior_model_and_active_cruise() {
    let dir = TestDir::new("posterior-inputs");
    let committed = setup_posterior(&dir);
    let cut = committed.get("evidence_cut").unwrap();
    let record = &records(&committed)[0];
    let doc = posterior::document(cut, record);
    let reject = |v: &Value, code, exit| {
        save_prior(&dir, v);
        assert_refusal(&show_prior(&dir, "ba"), code, exit);
    };
    fn edit<'a>(v: &'a mut Value, key: &str) -> &'a mut Value {
        let Value::Object(fields) = v else {
            unreachable!()
        };
        &mut fields.iter_mut().find(|(k, _)| k == key).unwrap().1
    }
    let mut ambiguous = doc.clone();
    let Value::Object(fields) = &mut ambiguous else {
        unreachable!()
    };
    fields.push(("trees".into(), Value::Array(vec![])));
    reject(&ambiguous, 218, 8);
    let mut wrong = doc.clone();
    *edit(&mut wrong, "stand") = Value::str("S2");
    reject(&wrong, 218, 8);
    for case in 0..3 {
        let mut wrong = doc.clone();
        let Value::Array(draws) = edit(edit(&mut wrong, "posterior"), "draws") else {
            unreachable!()
        };
        match case {
            0 => {
                draws.pop();
            }
            1 => draws[1] = draws[0].clone(),
            _ => {
                let Value::Array(lists) = edit(&mut draws[0], "particles") else {
                    unreachable!()
                };
                lists.pop();
            }
        }
        reject(&wrong, 218, 8);
    }
    let mut mismatch = doc.clone();
    let laws = edit(edit(&mut mismatch, "posterior"), "assumed_measurements");
    *laws = Value::str(posterior::ASSUMED.replace("points = 1", "points = 2"));
    reject(&mismatch, 218, 8);
    *edit(edit(&mut mismatch, "posterior"), "assumed_measurements") =
        Value::str(include_str!("../../../../registries/measurements.toml"));
    reject(&mismatch, 714, 3);
    save_prior(&dir, &doc);
    let before = store_contents(dir.path());
    assert_refusal(&ownership_read(&dir), 218, 8);
    let projection = process(
        &dir,
        &[
            "growth",
            "project",
            "--stand",
            "S1",
            "--cut",
            cut.as_str().unwrap(),
            "--regime",
            &Digest32([3; 32]).to_hex(),
            "--horizon",
            "2y",
            "--currency",
            "cubic",
        ],
        SIM_WORLD,
    );
    assert_refusal(&projection, 218, 8);
    assert_eq!(store_contents(dir.path()), before);

    let original = successful(show_prior(&dir, "vol"));
    let corrected = append(
        &dir,
        &committed,
        obj([
            ("kind", Value::str("Supersede")),
            ("replacement", posterior::cruise("11.75")),
            ("supersedes", record.clone()),
        ]),
        "1767225601000000",
    );
    assert_eq!(successful(show_prior(&dir, "vol")), original);
    let later = corrected.get("evidence_cut").unwrap();
    reject(&posterior::document(later, record), 218, 8);
    save_prior(&dir, &posterior::document(later, &records(&corrected)[0]));
    let revised = successful(show_prior(&dir, "vol"));
    assert!(quantity(measured(&revised), 0) < quantity(measured(&original), 0));
    let digest = measured(&revised)
        .get("posterior")
        .unwrap()
        .get("tally_digest")
        .unwrap();
    let id = fforest_core::ids::TallyRef::from_value(digest).unwrap();
    fs::write(
        dir.path()
            .join(format!("forest/tallies/{}.json", id.0.to_hex())),
        b"[]",
    )
    .unwrap();
    assert_refusal(&show_prior(&dir, "vol"), 218, 8);
}
