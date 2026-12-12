//! Create an inspectable synthetic stand in a new directory, without a ledger marker.
mod fixture;
use fforest_cli::verbs::generated::run;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_market::regime::encode_spec;
use std::{fs, path::Path};

fn main() -> Result<(), String> {
    let [base]: [String; 1] = std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: forest_stand NEW_DIRECTORY")?;
    let root = Path::new(&base);
    fs::create_dir(root).map_err(|e| format!("cannot create new directory {base}: {e}"))?;
    fixture::setup_store(root).map_err(|e| e.to_string())?;

    let command = |args: &[&str]| -> Result<Value, String> {
        let argv = ["forest"]
            .into_iter()
            .chain(args.iter().copied())
            .chain([
                "--store",
                base.as_str(),
                "--world",
                fixture::SIM_WORLD,
                "--json",
            ])
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let output = run(&argv, None);
        if output.exit != 0 {
            return Err(output.stderr);
        }
        canonical::decode(output.stdout.strip_suffix(b"\n").unwrap_or(&output.stdout))
            .map_err(|e| e.to_string())
    };
    let snapshot = command(&["inventory", "cut", "--as-of", "2026-01-01T00:00:00Z"])?;
    let cut = snapshot.get("evidence_cut").ok_or("missing cut")?;
    let cut_id = cut.as_str().ok_or("invalid cut")?;
    let class = "loblolly:si70:age15:planted";
    let card = fixture::sample_thin_card_envelope(class);
    for (name, value) in [
        ("forest/stands/S1.json", fixture::stand(cut, class, 10.0)),
        ("forest/cards.json", Value::Array(vec![card.to_value()])),
    ] {
        fs::write(
            root.join(name),
            canonical::encode(&value).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    }
    let spec = root.join("regime.json");
    fs::write(
        &spec,
        encode_spec(&fixture::legal_sim_thin_regime()).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let path = spec.to_str().ok_or("invalid path")?;
    let checked = command(&["regime", "check", "--spec", path])?;
    let regime = checked
        .get("payload")
        .and_then(|p| p.get("regime_id"))
        .and_then(Value::as_str)
        .ok_or("missing regime")?;
    let projected = command(&[
        "growth",
        "project",
        "--stand",
        "S1",
        "--regime",
        regime,
        "--cut",
        cut_id,
        "--currency",
        "cubic",
        "--horizon",
        "2y",
    ])?;
    let compiled = command(&[
        "regime", "compile", "--stand", "S1", "--spec", path, "--cut", cut_id,
    ])?;
    let column = compiled
        .get("payload")
        .and_then(|p| p.get("column_id"))
        .and_then(Value::as_str)
        .ok_or("missing column")?;
    let explained = command(&["regime", "explain", column])?;
    let saved = explained.get("payload").ok_or("missing explanation")?;
    let p = projected.get("payload").ok_or("missing projection")?;
    for key in ["step_witnesses", "terminal_state", "column_ref"] {
        if p.get(key).is_none() || p.get(key) != saved.get(key) {
            return Err(format!("projection disagrees with saved {key}"));
        }
    }
    let balance = saved
        .get("step_witnesses")
        .and_then(Value::as_array)
        .and_then(|v| v.first())
        .and_then(|s| s.get("balance"))
        .ok_or("missing first balance")?;
    let mut totals = Vec::new();
    for key in ["opening", "accretion", "mortality", "removals", "closing"] {
        let values = balance
            .get(key)
            .and_then(Value::as_array)
            .ok_or("missing product vector")?;
        let sum = values
            .iter()
            .map(f64::from_value)
            .sum::<Result<f64, _>>()
            .map_err(|e| e.to_string())?;
        totals.push((key.to_owned(), sum.to_value()));
    }
    totals.sort_by(|a, b| a.0.cmp(&b.0));
    let summary = obj([
        ("store", Value::str(&base)),
        ("world", Value::str(fixture::SIM_WORLD)),
        ("cut", cut.clone()),
        ("regime", Value::str(regime)),
        ("column", Value::str(column)),
        ("first_balance_ft3_per_ac", Value::Object(totals)),
    ]);
    let json = canonical::encode(&summary).map_err(|e| e.to_string())?;
    fs::write(root.join("example.json"), &json).map_err(|e| e.to_string())?;
    println!("{}", String::from_utf8(json).map_err(|e| e.to_string())?);
    Ok(())
}
