//! Execute a complete management class through the public process boundary.
use super::*;

const CLASS: &str = "loblolly:si70:age15:planted";

fn stand_document(cut: &str, id: &str, class: &str, dbh: f64, horizon: u16) -> Value {
    let bytes = canonical::encode(&fixture::stand(&Value::str(cut), class, dbh, horizon)).unwrap();
    canonical::decode(
        String::from_utf8(bytes)
            .unwrap()
            .replace("\"S1\"", &format!("\"{id}\""))
            .as_bytes(),
    )
    .unwrap()
}

fn save_stand(dir: &TestDir, id: &str, doc: &Value) {
    fs::write(
        dir.path().join(format!("forest/stands/{id}.json")),
        canonical::encode(doc).unwrap(),
    )
    .unwrap();
}

fn prepared() -> (TestDir, String, PathBuf) {
    let dir = TestDir::new("class-compile");
    let cut = supply_stand(&dir, CLASS, 10.0);
    save_stand(&dir, "S2", &stand_document(&cut, "S2", CLASS, 13.0, 3));
    fs::write(
        dir.path().join("forest/cards.json"),
        canonical::encode(&Value::Array(vec![
            sample_thin_card_envelope(CLASS).to_value(),
        ]))
        .unwrap(),
    )
    .unwrap();
    let spec = dir.path().join("regime.json");
    fs::write(&spec, encode_spec(&legal_sim_thin_regime()).unwrap()).unwrap();
    (dir, cut, spec)
}

fn compile(dir: &TestDir, cut: &str, spec: &Path, class: &str, preview: bool) -> Output {
    let mut args = vec![
        "regime",
        "compile",
        "--spec",
        spec.to_str().unwrap(),
        "--class",
        class,
        "--cut",
        cut,
    ];
    if preview {
        args.push("--dry-run");
    }
    process(dir, &args, SIM_WORLD)
}

fn columns(value: &Value) -> &[Value] {
    value
        .get("payload")
        .unwrap()
        .get("columns")
        .unwrap()
        .as_array()
        .unwrap()
}

fn set(doc: &mut Value, key: &str, value: Value) {
    let Value::Object(fields) = doc else {
        unreachable!()
    };
    fields.iter_mut().find(|(name, _)| name == key).unwrap().1 = value;
}

#[test]
fn process_class_compile_replays_every_stand_and_preserves_single_outputs() {
    let (dir, cut, spec) = prepared();
    // A prefix is not a class match. Its stale cut and absent footprint must
    // not turn it into a requested stand.
    save_stand(
        &dir,
        "S3",
        &stand_document(SIM_HEX, "S3", &format!("{CLASS}:other"), 11.0, 2),
    );
    let before = store_contents(dir.path());
    let preview = successful(compile(&dir, &cut, &spec, CLASS, true));
    let payload = preview.get("payload").unwrap();
    assert_eq!(payload.get("stand_count"), Some(&Value::Int(2)));
    assert_eq!(payload.get("boundaries"), Some(&Value::Int(7)));
    assert_eq!(
        payload.get("validity_basis"),
        Some(&Value::str("compiled_stand_boundaries"))
    );
    let rows = columns(&preview);
    assert_eq!(rows.len(), 2);
    for (row, stand) in rows.iter().zip(["S1", "S2"]) {
        assert_eq!(row.get("stand"), Some(&Value::str(stand)));
        let single = successful(process(
            &dir,
            &[
                "regime",
                "compile",
                "--spec",
                spec.to_str().unwrap(),
                "--stand",
                stand,
                "--cut",
                &cut,
                "--dry-run",
            ],
            SIM_WORLD,
        ));
        assert!(single.get("payload").unwrap().get("columns").is_none());
        for key in [
            "column_id",
            "column_ref",
            "production",
            "terminal_state",
            "regime_id",
        ] {
            assert_eq!(
                row.get(key),
                single.get("payload").unwrap().get(key),
                "{stand}: {key}"
            );
        }
        assert!(row.get("validity").is_some());
        assert!(row.get("obligations").is_some());
    }
    assert_ne!(rows[0].get("production"), rows[1].get("production"));
    assert_eq!(store_contents(dir.path()), before);

    let committed = successful(compile(&dir, &cut, &spec, CLASS, false));
    assert_eq!(
        committed
            .get("next_actions")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
    for (row, planned) in columns(&committed).iter().zip(rows) {
        let id = row.get("column_id").unwrap().as_str().unwrap();
        assert_eq!(row.get("column_id"), planned.get("column_id"));
        let explained = successful(process(&dir, &["regime", "explain", id], SIM_WORLD));
        assert_eq!(
            explained.get("payload").unwrap().get("production"),
            row.get("production")
        );
        assert_eq!(
            explained.get("payload").unwrap().get("validity"),
            row.get("validity")
        );
    }
    let retained = store_contents(dir.path());
    assert_eq!(
        successful(compile(&dir, &cut, &spec, CLASS, false)),
        committed
    );
    assert_eq!(store_contents(dir.path()), retained);
}

#[test]
fn process_class_compile_refuses_missing_or_invalid_members_before_any_publication() {
    let (dir, cut, spec) = prepared();
    let baseline = store_contents(dir.path());
    assert_refusal(&compile(&dir, &cut, &spec, "loblolly", false), 217, 6);
    assert_eq!(store_contents(dir.path()), baseline);
    for (field, value) in [("cut", Value::str(SIM_HEX)), ("horizon_y", Value::Int(0))] {
        let mut second = stand_document(&cut, "S2", CLASS, 13.0, 3);
        set(&mut second, field, value);
        save_stand(&dir, "S2", &second);
        let before = store_contents(dir.path());
        for preview in [true, false] {
            assert_refusal(&compile(&dir, &cut, &spec, CLASS, preview), 218, 8);
            assert_eq!(store_contents(dir.path()), before, "{field}");
        }
    }
}

#[test]
fn process_class_compile_checks_later_saved_conflicts_before_publishing_earlier_members() {
    let (dir, cut, spec) = prepared();
    let preview = successful(compile(&dir, &cut, &spec, CLASS, true));
    let rows = columns(&preview);
    let first = rows[0].get("column_id").unwrap().as_str().unwrap();
    let second = rows[1].get("column_id").unwrap().as_str().unwrap();
    let directory = dir.path().join("forest/columns");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join(format!("{second}.json")), b"{}").unwrap();
    let before = store_contents(dir.path());
    assert_refusal(&compile(&dir, &cut, &spec, CLASS, false), 218, 8);
    assert!(!directory.join(format!("{first}.json")).exists());
    assert_eq!(store_contents(dir.path()), before);
    assert_eq!(successful(compile(&dir, &cut, &spec, CLASS, true)), preview);
}
