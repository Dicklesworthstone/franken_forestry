//! Create an inspectable synthetic stand. The posterior fixtures append cruise evidence.
mod fixture;
mod posterior;
#[cfg(test)]
#[path = "../../tests/support/mod.rs"]
mod support;
mod value;
use fforest_cli::verbs::generated::run;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_growth::inventory::contrast::PhysicalCurrency;
use fforest_market::regime::{RegimeCurrency, encode_spec};
use std::{fs, path::Path};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    execute(&args)
}

fn cut_time(root: &Path, cut: &Value) -> Result<fforest_core::time::ForestTime, String> {
    use fforest_core::ids::EvidenceCutId;
    use fforest_growth::inventory::belief::{EvidenceCut, fmt_belief};

    let id = EvidenceCutId::from_value(cut).map_err(|e| e.to_string())?;
    let path = root
        .join("forest/cuts")
        .join(format!("{}.json", id.0.to_hex()));
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let saved = fmt_belief::decode::<EvidenceCut>(&bytes).map_err(|e| e.to_string())?;
    if saved.id != id {
        return Err("cruise cut identity mismatch".into());
    }
    Ok(saved.as_of)
}

/// The journal clock can fall between growth boundaries. Create a new
/// inclusive cut for the first January boundary on or after the append.
fn projection_time(root: &Path, cut: &Value) -> Result<fforest_core::time::ForestTime, String> {
    use fforest_core::time::{CivilDate, ForestTime};
    let (day, micros) = cut_time(root, cut)?.to_civil();
    let year = day.year() + i32::from(day.day_of_year() != 1 || micros != 0);
    let january = CivilDate::new(year, 1, 1).map_err(|e| e.to_string())?;
    ForestTime::from_civil(january, 0).ok_or("growth boundary outside the calendar".into())
}

fn execute(args: &[String]) -> Result<(), String> {
    let usage = "usage: forest_stand NEW_DIRECTORY [--two-stands] [--rotations] [--currency cubic|tons|biomass]
       forest_stand NEW_DIRECTORY (--posterior|--posterior-pair) [--with-regimes [--stocked]]
       forest_stand --value STORE TERMS.json [RANGE|FUNDING] [COL-A COL-B]
       forest_stand --prepare-settlements SNAPSHOT.json RULES.json CUTOFF_US
       forest_stand --settlement-variance FORECAST.json SNAPSHOT.json RULES.json CUTOFF_US
       forest_stand --inventory-value STORE QUOTES.json [--stand ID]
       forest_stand --posterior-value STORE QUOTES.json --stand ID
       forest_stand --compare-posterior STORE TERMS.json --stand ID HORIZON REGIME_A REGIME_B [RANGE|SURVEY|FUNDING]
       SURVEY = [FUNDING] (CHECK|--check-budget CENTS_AC CHECK CHECK)
       after a funded survey, append --observed one|two positive|negative once per paid check
       supply opening cash and budget before fees, survey_followup deducts the paid checks
       for --compare-posterior, --settlement-feedback PREPARED.json CENTS_AC can take --settlement-source SNAPSHOT.json RULES.json CUTOFF_US before the checks
       with a reserve, pay for checks first and fund one treatment for every possible stand given the results
       FUNDING = --cash-reserve CENTS_AC | --settlement-feedback SETTLEMENTS.json CENTS_AC
       --settlement-feedback compares original and revised rates at the same opening reserve using prior Sim amounts
       --cash-reserve tests opening USD cents per acre, costs first, without borrowing against terminal stock
       CHECK = --check-volume PRODUCT MIN_FT3_AC SENSITIVITY_PPM SPECIFICITY_PPM COST_CENTS_AC
       forest_stand --compare-ownership STORE TERMS.json HORIZON REGIME_A REGIME_B [RANGE]
       forest_stand --compare-ownership STORE TERMS.json HORIZON REGIME_A REGIME_B (--annual-cap-ft3 N|--capacity-range-ft3 LOW HIGH) [--flow-ft3 YEAR PRODUCT MIN MAX]...
       forest_stand --compare-ownership STORE TERMS.json HORIZON REGIME_A REGIME_B --annual-cap-ft3 N [--flow-ft3 YEAR PRODUCT MIN MAX]... --property-funding FILE
       forest_stand --compare-ownership STORE TERMS.json HORIZON REGIME_A REGIME_B --settlement-feedback SETTLEMENTS.json --annual-cap-ft3 N [--flow-ft3 YEAR PRODUCT MIN MAX]... [--property-funding FILE]
       forest_stand --compare-ownership STORE TERMS.json HORIZON REGIME_A REGIME_B --settlement-feedback PREPARED.json --settlement-source SNAPSHOT.json RULES.json CUTOFF_US --annual-cap-ft3 N [--flow-ft3 YEAR PRODUCT MIN MAX]... --property-funding FILE
       --property-funding uses opening and floor in whole-property USD@v0 cents, costs before receipts
       with either capacity option, repeat --separate-harvest STAND_A STAND_B YEARS alongside flows before offers or funding
       repeat --require-regime STAND REGIME_ID with the harvest limits to fix a stand to one of the two offered regimes
       add --price-for-pv PRODUCT TARGET_CENTS MAX_CENTS_PER_CCF before offers or funding for the lowest qualifying removal quote
       or --price-to-cut PRODUCT MAX_CENTS_PER_CCF for the first quote that beats retaining all of that product
       after --annual-cap-ft3 N and any harvest limits, repeat --capacity-offer FT3 UPFRONT_CENTS before --property-funding FILE to compare upgrades
       with offers, --settlement-feedback also tests keeping the original purchase and --opening-range-cents sweeps the budget before purchase
       with --settlement-feedback and --property-funding, add --minimax-regret before offers to choose a plan for both rate cases
       with --property-funding replace --annual-cap-ft3 N by --capacity-range-ft3 LOW HIGH to vary capacity at fixed cash
       append --opening-range-cents LOW HIGH after --property-funding FILE for inclusive cash breakpoints
       --settlement-source verifies the complete prepared report through the given cutoff, no later than the inventory cut
       RANGE = (--price-range|--stock-price-range|--shared-price-range) PRODUCT LOW_CENTS HIGH_CENTS";
    if matches!(args, [flag] if matches!(flag.as_str(), "--help" | "-h")) {
        println!("{usage}");
        return Ok(());
    }
    if matches!(
        args.first().map(String::as_str),
        Some(
            "--value"
                | "--prepare-settlements"
                | "--settlement-variance"
                | "--inventory-value"
                | "--posterior-value"
                | "--compare-posterior"
                | "--compare-ownership"
        )
    ) {
        let [mode, base, file, options @ ..] = args else {
            return Err(usage.into());
        };
        let result = match mode.as_str() {
            "--prepare-settlements" => value::prepare_settlements(base, file, options)?,
            "--settlement-variance" => value::settlement_variance(base, file, options)?,
            "--inventory-value" => value::inventory_value(base, file, options)?,
            "--posterior-value" => value::posterior_value(base, file, options)?,
            "--compare-posterior" => value::posterior_comparison(base, file, options)?,
            "--compare-ownership" => value::compare_ownership(base, file, options)?,
            _ => value::compare(base, file, options)?,
        };
        let json = canonical::encode(&result).map_err(|e| e.to_string())?;
        println!("{}", String::from_utf8(json).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let (base, options) = args.split_first().ok_or(usage)?;
    if base.starts_with('-') {
        return Err(usage.into());
    }
    let pair = options.first().is_some_and(|s| s == "--posterior-pair");
    let ensemble = pair || options.first().is_some_and(|s| s == "--posterior");
    let (with_regimes, stocked, options) = if ensemble {
        let (regimes, stocked) = match &options[1..] {
            [] => (false, false),
            [r] if r == "--with-regimes" => (true, false),
            [r, s] if r == "--with-regimes" && s == "--stocked" => (true, true),
            _ => return Err(usage.into()),
        };
        (regimes, stocked, &[][..])
    } else {
        (false, false, options)
    };
    let paired = options.first().is_some_and(|s| s == "--two-stands");
    let options = &options[usize::from(paired)..];
    let rotations = options.first().is_some_and(|s| s == "--rotations");
    let currency = match &options[usize::from(rotations)..] {
        [] => PhysicalCurrency::Cubic,
        [flag, name]
            if flag == "--currency" && matches!(name.as_str(), "cubic" | "tons" | "biomass") =>
        {
            fforest_cli::forest::parse_physical_currency(name).map_err(|_| usage)?
        }
        _ => return Err(usage.into()),
    };
    if paired && currency != PhysicalCurrency::Cubic {
        return Err("--two-stands requires cubic regimes".into());
    }
    let horizon = if rotations {
        fixture::ROTATION_YEARS
    } else {
        2
    };
    let regime = |spec| {
        let spec = fixture::in_currency(spec, currency);
        if rotations {
            fixture::rotations(spec)
        } else {
            spec
        }
    };
    let root = Path::new(base);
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
    if ensemble {
        let write = |name: &str, value: &Value| {
            fs::write(
                root.join(name),
                canonical::encode(value).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())
        };
        let first = posterior::cruise("12");
        let plot = if pair {
            Value::Array(vec![first, posterior::cruise("11.875")])
        } else {
            first
        };
        write("plot.json", &plot)?;
        let committed = command(&[
            "inventory",
            "assimilate",
            "--cut",
            cut_id,
            "--evidence",
            root.join("plot.json").to_str().ok_or("invalid path")?,
        ])?;
        let records = committed
            .get("payload")
            .and_then(|p| p.get("appended_records"))
            .and_then(Value::as_array)
            .ok_or("missing cruise records")?;
        let cut = committed.get("evidence_cut").ok_or("missing cruise cut")?;
        if records.len() != 1 + usize::from(pair) {
            return Err("unexpected cruise record count".into());
        }
        let prior = if with_regimes {
            let at = projection_time(root, cut)?;
            let boundary = command(&["inventory", "cut", "--as-of", &at.as_micros().to_string()])?;
            let cut = boundary
                .get("evidence_cut")
                .ok_or("missing projection cut")?;
            let mut regimes = Vec::new();
            for (name, spec) in [
                ("harvest", posterior::harvest()),
                ("hold", posterior::hold()),
            ] {
                let path = root.join(format!("{name}.json"));
                fs::write(&path, encode_spec(&spec).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
                let checked = command(&[
                    "regime",
                    "check",
                    "--spec",
                    path.to_str().ok_or("invalid path")?,
                ])?;
                let id = checked
                    .get("payload")
                    .and_then(|p| p.get("regime_id"))
                    .ok_or("missing regime")?;
                regimes.push((name, id.clone()));
            }
            write("regimes.json", &obj(regimes))?;
            if stocked {
                posterior::with_density(cut, records, at, [100, 120])
            } else {
                posterior::with_projection(cut, records, at)
            }
        } else if pair {
            posterior::sequence(cut, records)
        } else {
            posterior::document(cut, &records[0])
        };
        write("forest/stands/S1.json", &prior)?;
        let report = command(&[
            "inventory",
            "show",
            "--stand",
            "S1",
            "--support",
            "stand",
            "--quantity",
            "tpa,ba,vol",
        ])?;
        write("example.json", &report)?;
        println!(
            "{}",
            String::from_utf8(canonical::encode(&report).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    let class = "loblolly:si70:age15:planted";
    let card = fixture::sample_thin_card_envelope(class);
    let mut stand = fixture::stand(cut, class, 10.0, horizon);
    if paired {
        // At 220 trees per acre, 13 inches gives about 203 ft²/ac,
        // within the assumed thinning card's 40..=220 ft²/ac support.
        let second = fixture::mapped_stand("S2", cut, class, 13.0, horizon);
        fs::write(
            root.join("forest/stands/S2.json"),
            canonical::encode(&second).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    }
    if currency != PhysicalCurrency::Cubic {
        fixture::supply_conversions(root, &mut stand).map_err(|e| e.to_string())?;
    }
    for (name, value) in [
        ("forest/stands/S1.json", stand),
        ("forest/cards.json", Value::Array(vec![card.to_value()])),
    ] {
        fs::write(
            root.join(name),
            canonical::encode(&value).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    }
    let thin = simulate(
        &root.join("regime.json"),
        &regime(fixture::legal_sim_thin_regime()),
        horizon,
        cut_id,
        &command,
    )?;
    let hold = simulate(
        &root.join("unthinned.json"),
        &regime(fixture::unthinned_regime()),
        horizon,
        cut_id,
        &command,
    )?;
    let shared = if rotations { 6 } else { 0 };
    if thin.events != shared + 1 || hold.events != shared || thin.column == hold.column {
        return Err("expected one thinning and a distinct unthinned column".into());
    }
    let difference = compare(&thin.production, &hold.production)?;
    let balance = thin
        .saved
        .get("step_witnesses")
        .and_then(Value::as_array)
        .and_then(|v| v.first())
        .and_then(|s| s.get("balance"))
        .ok_or("missing first balance")?;
    let mut totals = Vec::new();
    for key in [
        "opening",
        "accretion",
        "mortality",
        "removals",
        "storage_adjustment",
        "closing",
    ] {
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
    let converted = if currency != PhysicalCurrency::Cubic {
        let a = thin
            .production
            .get("converted")
            .ok_or("missing thin conversion")?;
        let b = hold
            .production
            .get("converted")
            .ok_or("missing unthinned conversion")?;
        for key in ["unit", "cards", "opening", "cubic_metres_per_cubic_foot"] {
            if a.get(key).is_none() || a.get(key) != b.get(key) {
                return Err(format!("incompatible conversion {key}"));
            }
        }
        Some(obj([
            ("unit", a.get("unit").unwrap().clone()),
            ("difference", difference_in_units(a, b)?),
        ]))
    } else {
        None
    };
    let mut summary = thin.summary();
    if let Some(delta) = converted {
        summary.push(("thin_minus_unthinned_converted", delta));
    }
    summary.extend([
        ("store", Value::str(base)),
        ("world", Value::str(fixture::SIM_WORLD)),
        ("cut", cut.clone()),
        ("unthinned", obj(hold.summary())),
        ("thin_minus_unthinned_ft3_per_ac", difference),
        ("first_balance_ft3_per_ac", Value::Object(totals)),
    ]);
    let summary = obj(summary);
    let json = canonical::encode(&summary).map_err(|e| e.to_string())?;
    fs::write(root.join("example.json"), &json).map_err(|e| e.to_string())?;
    println!("{}", String::from_utf8(json).map_err(|e| e.to_string())?);
    Ok(())
}

struct Arm {
    regime: String,
    column: String,
    production: Value,
    validity: Value,
    events: usize,
    saved: Value,
}

impl Arm {
    fn summary(self) -> Vec<(&'static str, Value)> {
        let mut fields = vec![
            ("regime", Value::str(self.regime)),
            ("column", Value::str(self.column)),
            ("production", self.production),
        ];
        if let Some(r) = self.saved.get("rotation").filter(|r| **r != Value::Null) {
            fields.push(("rotation", r.clone()));
            fields.push(("validity", self.validity));
        }
        fields
    }
}

fn simulate(
    spec: &Path,
    regime_spec: &fforest_market::regime::RegimeSpec,
    horizon: u16,
    cut_id: &str,
    command: &impl Fn(&[&str]) -> Result<Value, String>,
) -> Result<Arm, String> {
    fs::write(spec, encode_spec(regime_spec).map_err(|e| e.to_string())?)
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
        match regime_spec.currency {
            RegimeCurrency::Physical(PhysicalCurrency::Cubic) => "cubic",
            RegimeCurrency::Physical(PhysicalCurrency::GreenTons) => "tons",
            RegimeCurrency::Physical(PhysicalCurrency::BiomassCarbonStock) => "biomass",
            _ => return Err("unsupported example currency".into()),
        },
        "--horizon",
        &format!("{horizon}y"),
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
    for key in [
        "rotation",
        "step_witnesses",
        "terminal_state",
        "column_ref",
        "production",
    ] {
        if p.get(key).is_none() || p.get(key) != saved.get(key) {
            return Err(format!("projection disagrees with saved {key}"));
        }
    }
    let production = saved.get("production").ok_or("missing production")?;
    let result = compiled.get("payload").ok_or("missing compiled result")?;
    if result.get("rotation") != saved.get("rotation")
        || result.get("production") != Some(production)
        || p.get("receipt_digest").and_then(Value::as_str) != column.strip_prefix("COL-")
    {
        return Err("compiled column differs from projection".into());
    }
    let events = saved
        .get("triggers_fired")
        .and_then(Value::as_array)
        .ok_or("missing events")?
        .len();
    Ok(Arm {
        regime: regime.to_owned(),
        column: column.to_owned(),
        production: production.clone(),
        validity: p.get("validity").ok_or("missing validity")?.clone(),
        events,
        saved: saved.clone(),
    })
}

/// Report a physical difference on a single realization. No ranking or price.
fn compare(thin: &Value, hold: &Value) -> Result<Value, String> {
    let basis = thin.get("basis").ok_or("missing projection basis")?;
    if basis.as_object().is_none()
        || thin.get("opening").is_none()
        || hold.get("basis") != Some(basis)
        || thin.get("unit").and_then(Value::as_str) != Some("ft3/ac")
        || hold.get("unit") != thin.get("unit")
        || thin.get("opening") != hold.get("opening")
    {
        return Err("incompatible stand projections".into());
    }
    difference_in_units(thin, hold)
}

fn difference_in_units(thin: &Value, hold: &Value) -> Result<Value, String> {
    let delta = |key| -> Result<Value, String> {
        let amount = |v: &Value| {
            f64::from_value(v.get(key).ok_or("missing quantity")?).map_err(|e| e.to_string())
        };
        Ok((amount(thin)? - amount(hold)?).to_value())
    };
    Ok(obj([
        ("standing", delta("standing")?),
        ("removals", delta("removals")?),
        ("standing_plus_removals", delta("standing_plus_removals")?),
    ]))
}

#[test]
fn posterior_example_reopens_the_retained_cruise() {
    let scratch = support::TestDir::new("posterior-example");
    let root = scratch.path().join("observed");
    let base = root.to_str().unwrap();
    fforest_cli::with_test_env(
        &[
            ("FFOREST_STORAGE_EVIDENCE", &"ee".repeat(32)),
            ("FFOREST_LEDGER_CLOCK_US", "1767225601000000"),
        ],
        || execute(&[base.to_owned(), "--posterior".into()]),
    )
    .unwrap();
    let bytes = fs::read(root.join("example.json")).unwrap();
    let report = canonical::decode(&bytes).unwrap();
    assert!(report.get("realization_set").unwrap() != &Value::Null);
    let quotes = scratch.path().join("prices.json");
    fs::write(&quotes, br#"{"cents_per_ccf":{"Sawlog":6500}}"#).unwrap();
    let error = value::inventory_value(
        base,
        quotes.to_str().unwrap(),
        &["--stand".into(), "S1".into()],
    )
    .unwrap_err();
    assert!(error.contains("requires a single opening"), "{error}");
}

#[test]
fn paired_cruises_reprice_complete_lists() {
    let scratch = support::TestDir::new("posterior-pair-value");
    let root = scratch.path().join("observed");
    let base = root.to_str().unwrap();
    fforest_cli::with_test_env(
        &[
            ("FFOREST_STORAGE_EVIDENCE", &"ee".repeat(32)),
            ("FFOREST_LEDGER_CLOCK_US", "1767225601000000"),
        ],
        || execute(&[base.to_owned(), "--posterior-pair".into()]),
    )
    .unwrap();
    let quotes = scratch.path().join("prices.json");
    let value = |args: &[String]| value::posterior_value(base, quotes.to_str().unwrap(), args);
    let stand = ["--stand".into(), "S1".into()];
    assert!(value(&[]).unwrap_err().contains("--stand ID"));
    fs::write(&quotes, br#"{"cents_per_ccf":{"Sawlog":6500}}"#).unwrap();
    assert!(value(&stand).unwrap_err().contains("ChipNSaw"));
    fs::write(
        &quotes,
        br#"{"cents_per_ccf":{"ChipNSaw":2800,"Sawlog":6500}}"#,
    )
    .unwrap();
    // Compare both reports as readers see them. Canonical encoding orders
    // object fields and writes a whole-number ESS such as 8.0 as 8.
    let bytes = canonical::encode(&value(&stand).unwrap()).unwrap();
    let report = canonical::decode(&bytes).unwrap();
    let prior = canonical::decode(&fs::read(root.join("example.json")).unwrap()).unwrap();
    for key in [
        "evidence_cut",
        "spec_hash",
        "realization_set",
        "ess",
        "flags",
        "calibration_flag",
        "validity",
    ] {
        assert_eq!(report.get(key).unwrap(), prior.get(key).unwrap(), "{key}");
    }
    fn inventory(v: &Value) -> &Value {
        &v.get("payload")
            .unwrap()
            .get("target")
            .unwrap()
            .get("stands")
            .unwrap()
            .as_array()
            .unwrap()[0]
    }
    for key in ["stand", "as_of", "belief", "posterior"] {
        assert_eq!(
            inventory(&report).get(key).unwrap(),
            inventory(&prior).get(key).unwrap(),
            "{key}"
        );
    }
    let volume = &inventory(&prior)
        .get("measurements")
        .unwrap()
        .as_array()
        .unwrap()[2];
    assert_eq!(
        inventory(&report)
            .get("measurements")
            .unwrap()
            .as_array()
            .unwrap(),
        std::slice::from_ref(volume)
    );
    let mark = report.get("payload").unwrap().get("valuation").unwrap();
    assert_eq!(mark.get("positive_mass_lists"), Some(&Value::Int(512)));
    assert_eq!(mark.get("mean_cents"), Some(&Value::Int(48778)));
    assert_eq!(mark.get("p05_cents"), Some(&Value::Int(21708)));
    assert_eq!(mark.get("p50_cents"), Some(&Value::Int(36179)));
    assert_eq!(mark.get("p95_cents"), Some(&Value::Int(85765)));
}

#[cfg(test)]
fn doubled_harvest_quotes() -> String {
    include_str!("stock_terms.json")
        .replacen("\"ChipNSaw\":4500", "\"ChipNSaw\":9000", 1)
        .replacen("\"Sawlog\":6500", "\"Sawlog\":13000", 1)
        .replacen("\"Pulpwood\":1800", "\"Pulpwood\":3600", 1)
}

#[test]
fn compare_live_ownership_reproduces_saved_stand_and_reverses() {
    let scratch = support::TestDir::new("ownership-comparison");
    let root = scratch.path().join("paired");
    let base = root.to_str().unwrap();
    execute(&[base.to_owned(), "--two-stands".into()]).unwrap();
    let file = scratch.path().join("terms.json");
    fs::write(&file, include_str!("stock_terms.json")).unwrap();
    let price = file.to_str().unwrap();
    let saved = value::compare(base, price, &[]).unwrap();
    let regime = |key| {
        saved
            .get(key)
            .unwrap()
            .get("regime")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned()
    };
    let mut args = ["2y".to_owned(), regime("a"), regime("b")];
    let run = |args: &[String]| value::compare_ownership(base, price, args);
    let v = run(&args).unwrap();
    let rows = v.get("stands").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for arm in ["a", "b"] {
        assert_eq!(rows[0].get(arm), saved.get(arm));
        assert_ne!(rows[0].get(arm), rows[1].get(arm));
    }
    args.swap(1, 2);
    let reversed = run(&args).unwrap();
    assert_eq!(v.get("a_pv_cents"), reversed.get("b_pv_cents"));
    assert_eq!(v.get("b_pv_cents"), reversed.get("a_pv_cents"));
    let diff =
        |report: &Value| i128::from_value(report.get("a_minus_b_pv_cents").unwrap()).unwrap();
    assert_eq!(diff(&v), -1922);
    assert_eq!(diff(&v), -diff(&reversed));
    args.swap(1, 2);
    // Uniform A removes timber. A zero cap must keep B on both stands.
    let mut limited = args.to_vec();
    limited.extend(["--annual-cap-ft3", "0"].map(str::to_owned));
    let constrained = run(&limited).unwrap();
    let plan = constrained.get("harvest_plan").unwrap();
    assert_eq!(plan.get("all_a_feasible"), Some(&false.to_value()));
    assert_eq!(plan.get("all_b_feasible"), Some(&true.to_value()));
    let selected = plan.get("selected").unwrap();
    assert_eq!(selected.get("pv_cents"), v.get("b_pv_cents"));
    let chosen = selected.get("assignments").unwrap().as_array().unwrap();
    assert_eq!(chosen.len(), 2);
    for (choice, stand) in chosen.iter().zip(rows) {
        assert_eq!(choice.get("stand"), stand.get("stand"));
        assert_eq!(choice.get("regime"), Some(&Value::str(&args[2])));
    }
    assert_eq!(constrained.get("stands"), v.get("stands"));
    limited.extend(["--flow-ft3", "0", "Sawlog", "1", "100"].map(str::to_owned));
    let impossible = run(&limited).unwrap();
    let plan = impossible.get("harvest_plan").unwrap();
    assert_eq!(plan.get("selected"), Some(&Value::Null));
    assert_eq!(
        plan.get("status"),
        Some(&Value::str("infeasible_for_offered_pairs"))
    );
    assert!(run(&limited[..limited.len() - 1]).is_err());
    limited[4] = "-1".into();
    assert!(run(&limited).is_err());
    for (flag, key, first, last) in [
        ("--stock-price-range", "stock_price_range", "a", "b"),
        ("--price-range", "price_range", "b", "a"),
        ("--shared-price-range", "shared_price_range", "b", "b"),
    ] {
        let mut sweep = args.to_vec();
        sweep.extend([flag, "Sawlog", "0", "12000"].map(str::to_owned));
        let priced = run(&sweep).unwrap();
        assert_eq!(priced.get("stands"), v.get("stands"));
        assert_eq!(diff(&priced), diff(&v));
        let bands = priced
            .get(key)
            .unwrap()
            .get("bands")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(
            bands.first().unwrap().get("higher_pv"),
            Some(&Value::str(first))
        );
        assert_eq!(
            bands.last().unwrap().get("higher_pv"),
            Some(&Value::str(last))
        );
        if key == "stock_price_range" {
            assert_eq!(
                bands[0].get("a_minus_b_at_low_cents"),
                Some(&39884_i128.to_value())
            );
        } else if key == "shared_price_range" {
            assert_eq!(bands.len(), 1);
        }
        assert!(run(&sweep[..6]).is_err());
        sweep[5] = "12001".into();
        assert!(run(&sweep).is_err());
    }
    let mut trial = args.to_vec();
    trial.extend(["--capacity-range-ft3", "0", "1000"].map(str::to_owned));
    fs::write(&file, doubled_harvest_quotes()).unwrap();
    let report = run(&trial).unwrap();
    let bands = report.get("capacity_range").unwrap().as_array().unwrap();
    assert_eq!(bands.len(), 4);
    for (band, (first, last, pv)) in bands.iter().zip([
        (0_u64, 216_u64, 121416_i128),
        (217, 665, 129591),
        (666, 881, 164306),
        (882, 1000, 172481),
    ]) {
        assert_eq!(band.get("first_ft3"), Some(&first.to_value()));
        assert_eq!(band.get("last_ft3"), Some(&last.to_value()));
        assert_eq!(band.get("pv_cents"), Some(&pv.to_value()));
    }
    let mix = bands[1].get("assignments").unwrap().as_array().unwrap();
    assert_eq!(mix[0].get("regime"), Some(&Value::str(&args[1])));
    assert_eq!(mix[1].get("regime"), Some(&Value::str(&args[2])));
    let switched = bands[2].get("assignments").unwrap().as_array().unwrap();
    assert_eq!(switched[0].get("regime"), Some(&Value::str(&args[2])));
    assert_eq!(switched[1].get("regime"), Some(&Value::str(&args[1])));
    assert!(
        report
            .get("harvest_plan")
            .unwrap()
            .get("separation")
            .is_none()
    );
    trial.extend(["--separate-harvest", "S2", "S1", "1"].map(str::to_owned));
    let spaced = run(&trial).unwrap();
    let range = spaced.get("capacity_range").unwrap().as_array().unwrap();
    assert_eq!(range.len(), 3);
    assert_eq!(range[2].get("first_ft3"), Some(&666_u64.to_value()));
    assert_eq!(range[2].get("last_ft3"), Some(&1000_u64.to_value()));
    let plan = spaced.get("harvest_plan").unwrap();
    let rule = &plan.get("separation").unwrap().as_array().unwrap()[0];
    assert_eq!(rule.get("first"), Some(&Value::str("S1")));
    assert_eq!(rule.get("second"), Some(&Value::str("S2")));
    assert_eq!(
        rule.get("independent_within_limits"),
        Some(&false.to_value())
    );
    assert_eq!(rule.get("selected_within_limits"), Some(&true.to_value()));
    let selected = plan.get("selected").unwrap();
    assert_eq!(selected.get("assignments"), bands[2].get("assignments"));
    assert_eq!(selected.get("pv_cents"), Some(&164306_i128.to_value()));
    assert_eq!(
        plan.get("independent_pv_cents"),
        Some(&172481_i128.to_value())
    );
    let mut fixed = trial.clone();
    fixed.extend(["--require-regime", "S1", &args[1]].map(str::to_owned));
    for _ in 0..2 {
        let committed = run(&fixed).unwrap();
        let plan = committed.get("harvest_plan").unwrap();
        let required = &plan.get("required_regimes").unwrap().as_array().unwrap()[0];
        assert_eq!(required.get("stand"), Some(&Value::str("S1")));
        assert_eq!(required.get("regime"), Some(&Value::str(&args[1])));
        let chosen = plan.get("selected").unwrap();
        assert_eq!(chosen.get("pv_cents"), Some(&129591_i128.to_value()));
        assert_eq!(chosen.get("assignments"), bands[1].get("assignments"));
        let range = committed.get("capacity_range").unwrap().as_array().unwrap();
        assert_eq!(range.len(), 2);
        assert_eq!(range[0].get("pv_cents"), Some(&Value::Null));
        assert_eq!(range[1].get("first_ft3"), Some(&217_u64.to_value()));
        fixed.swap(1, 2);
    }
    fixed.pop();
    assert!(run(&fixed).is_err());
    fixed.push("unknown-regime".into());
    assert!(run(&fixed).is_err());
    trial.extend(["--flow-ft3", "0", "Sawlog", "1000", "1000"].map(str::to_owned));
    let blocked = run(&trial).unwrap();
    let plan = blocked.get("harvest_plan").unwrap();
    assert_eq!(plan.get("selected"), Some(&Value::Null));
    assert_eq!(
        plan.get("separation").unwrap().as_array().unwrap()[0].get("selected_within_limits"),
        Some(&Value::Null)
    );
    for invalid in ["-1", "0", "0.5", "65536"] {
        trial[9] = invalid.to_owned();
        assert!(run(&trial).is_err());
    }
    assert!(run(&trial[..9]).is_err());
    assert!(run(&args[..2]).is_err());
    args[0] = "0y".into();
    assert!(run(&args).is_err());
    args[0] = "2y".into();
    args[1] = args[2].clone();
    assert!(run(&args).is_err());
}

#[test]
fn required_thinning_needs_the_full_opening_after_paying_for_capacity() {
    let scratch = support::TestDir::new("required-thin");
    let root = scratch.path().join("paired");
    let base = root.to_str().unwrap();
    execute(&[base.to_owned(), "--two-stands".into()]).unwrap();
    let file = scratch.path().join("terms.json");
    fs::write(&file, doubled_harvest_quotes()).unwrap();
    let funding = scratch.path().join("funding.json");
    fs::write(&funding, include_str!("funding.json")).unwrap();
    let price = file.to_str().unwrap();
    let saved = value::compare(base, price, &[]).unwrap();
    let arm = |key| {
        saved
            .get(key)
            .unwrap()
            .get("regime")
            .unwrap()
            .as_str()
            .unwrap()
    };
    let args = [
        "2y",
        arm("a"),
        arm("b"),
        "--annual-cap-ft3",
        "0",
        "--require-regime",
        "S1",
        arm("a"),
        "--separate-harvest",
        "S1",
        "S2",
        "1",
        "--capacity-offer",
        "1000",
        "120",
        "--property-funding",
        funding.to_str().unwrap(),
        "--opening-range-cents",
        "1999",
        "2000",
    ]
    .map(str::to_owned);
    let result = value::compare_ownership(base, price, &args).unwrap();
    let funded = result.get("funded_harvest").unwrap();
    assert_eq!(
        funded.get("plan").unwrap().get("selected"),
        Some(&Value::Null)
    );
    let menu = funded.get("capacity_offers").unwrap();
    let bands = menu.get("opening_range").unwrap().as_array().unwrap();
    assert_eq!(bands.len(), 2);
    assert_eq!(bands[0].get("selected"), Some(&Value::Null));
    let winner = bands[1].get("selected").unwrap();
    assert_eq!(winner.get("net_pv_cents"), Some(&129471_i128.to_value()));
    assert_eq!(
        winner.get("required_opening_cents"),
        Some(&2000_i128.to_value())
    );
    let jobs = winner.get("assignments").unwrap();
    assert_eq!(menu.get("selected").unwrap().get("assignments"), Some(jobs));
    let jobs = jobs.as_array().unwrap();
    assert_eq!(jobs[0].get("regime"), Some(&Value::str(arm("a"))));
    assert_eq!(jobs[1].get("regime"), Some(&Value::str(arm("b"))));
}

#[test]
fn a_common_harvest_and_a_common_purchase_can_choose_different_limits() {
    let scratch = support::TestDir::new("minimax");
    let store = scratch.path().join("paired");
    let base = store.to_str().unwrap();
    execute(&[base.into(), "--two-stands".into()]).unwrap();
    let write = |name, content: &[u8]| {
        let file = scratch.path().join(name);
        fs::write(&file, content).unwrap();
        file.to_str().unwrap().to_owned()
    };
    let terms = write("higher.json", doubled_harvest_quotes().as_bytes());
    let cash = write(
        "funds.json",
        include_str!("funding.json")
            .replace("2000", "4000")
            .as_bytes(),
    );
    let snapshot = write("snapshot.json", include_bytes!("crew_snapshot.json"));
    let rules = write("rules.json", include_bytes!("crew_rules.json"));
    let prepared = value::prepare_settlements(&snapshot, &rules, &["5".into()]).unwrap();
    let sample = write("sample.json", &canonical::encode(&prepared).unwrap());
    let saved = value::compare(base, &terms, &[]).unwrap();
    let arm = |key| {
        saved
            .get(key)
            .unwrap()
            .get("regime")
            .unwrap()
            .as_str()
            .unwrap()
    };
    let start = ["2y", arm("a"), arm("b")];
    let feedback = [
        "--settlement-feedback",
        &sample,
        "--settlement-source",
        &snapshot,
        &rules,
        "5",
    ];
    let limit = ["--annual-cap-ft3", "0"];
    let bids = [
        "--capacity-offer",
        "1000",
        "2000",
        "--capacity-offer",
        "300",
        "100",
    ];
    let funds = ["--property-funding", &cash];
    let flag = ["--minimax-regret"];
    let run = |parts: &[&[&str]]| {
        let args = parts
            .iter()
            .flat_map(|p| p.iter().map(|s| s.to_string()))
            .collect::<Vec<_>>();
        value::compare_ownership(base, &terms, &args)
    };
    assert!(run(&[&start, &limit, &flag, &funds]).is_err());
    assert!(run(&[&start, &feedback, &limit, &flag]).is_err());
    assert!(run(&[&start, &feedback, &limit, &flag, &flag, &funds]).is_err());
    let ordinary = run(&[&start, &feedback, &limit, &bids, &funds]).unwrap();
    let both = run(&[&start, &feedback, &limit, &flag, &bids, &funds]).unwrap();
    for key in ["funded_harvest", "harvest_plan", "settlement_source"] {
        assert_eq!(ordinary.get(key), both.get(key));
    }
    let old = ordinary.get("settlement_feedback").unwrap();
    let revised = both.get("settlement_feedback").unwrap();
    assert_eq!(
        old.get("capacity_commitment"),
        revised.get("capacity_commitment")
    );
    assert!(old.get("minimax_regret").is_none());
    let study = revised.get("minimax_regret").unwrap();
    println!(
        "HARVEST_REGRET {}",
        String::from_utf8(canonical::encode(study).unwrap()).unwrap()
    );
    assert_eq!(study.get("status"), Some(&Value::str("fixed_and_flexible")));
    assert_eq!(
        study.get("benchmark_choice_changes"),
        Some(&true.to_value())
    );
    let fixed = study.get("fixed").unwrap();
    let later = study.get("flexible").unwrap();
    let cap = |p: &Value| u64::from_value(p.get("annual_capacity_ft3").unwrap()).unwrap();
    assert_eq!(cap(study.get("original_best").unwrap()), 1000);
    assert_eq!(cap(study.get("revised_best").unwrap()), 300);
    for case in ["original", "revised"] {
        assert_eq!(cap(fixed.get(case).unwrap()), 300);
        assert_eq!(cap(later.get(case).unwrap()), 1000);
    }
    let jobs = |p: &Value, case: &str| p.get(case).unwrap().get("assignments").unwrap().clone();
    assert_eq!(jobs(fixed, "original"), jobs(fixed, "revised"));
    assert_ne!(jobs(later, "original"), jobs(later, "revised"));
    assert_eq!(later.get("worst_regret_cents"), Some(&9853_i128.to_value()));
    assert_eq!(study.get("strict_reduction"), Some(&true.to_value()));
    let alone = run(&[&start, &feedback, &limit, &flag, &funds]).unwrap();
    let stable = alone
        .get("settlement_feedback")
        .unwrap()
        .get("minimax_regret")
        .unwrap();
    assert_eq!(
        stable.get("benchmark_choice_changes"),
        Some(&false.to_value())
    );
    assert_eq!(
        stable.get("worst_regret_reduction_cents"),
        Some(&0_i128.to_value())
    );
}

#[test]
fn minimum_sawlog_quote_prices_the_purchase_and_rechecks_the_crew_bill() {
    let scratch = support::TestDir::new("price-for-pv");
    let root = scratch.path().join("paired");
    let base = root.to_str().unwrap();
    execute(&[base.to_owned(), "--two-stands".into()]).unwrap();
    let write = |name, content: &str| {
        let path = scratch.path().join(name);
        fs::write(&path, content).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let terms = write("higher.json", &doubled_harvest_quotes());
    let funding = write("funding.json", include_str!("funding.json"));
    let sample = write(
        "crew.json",
        &include_str!("settlements.json").replace("-440.00", "-740.00"),
    );
    let saved = value::compare(base, &terms, &[]).unwrap();
    let regime = |key| {
        saved
            .get(key)
            .unwrap()
            .get("regime")
            .unwrap()
            .as_str()
            .unwrap()
    };
    let mut args = [
        "2y",
        regime("a"),
        regime("b"),
        "--settlement-feedback",
        &sample,
        "--annual-cap-ft3",
        "0",
        "--separate-harvest",
        "S1",
        "S2",
        "1",
        "--require-regime",
        "S2",
        regime("a"),
    ]
    .map(str::to_owned)
    .to_vec();
    let payment = [
        "--capacity-offer",
        "1000",
        "120",
        "--property-funding",
        &funding,
    ]
    .map(str::to_owned);
    let run = |args: &[String]| value::compare_ownership(base, &terms, args);
    let ordinary = run(&[args.as_slice(), &payment].concat()).unwrap();
    let cut = ["--price-to-cut", "Sawlog", "13000"].map(str::to_owned);
    let forced = run(&[args.as_slice(), &cut, &payment].concat()).unwrap();
    assert_eq!(
        forced.get("price_to_cut").unwrap().get("status"),
        Some(&Value::str("no_feasible_retention_plan"))
    );
    let free = run(&[&args[..args.len() - 3], &cut, &payment].concat()).unwrap();
    let retention = free.get("price_to_cut").unwrap();
    assert_eq!(
        retention.get("retention").unwrap().get("removes_product"),
        Some(&false.to_value())
    );
    assert_eq!(
        free.get("settlement_feedback")
            .unwrap()
            .get("updated_price_to_cut")
            .unwrap()
            .get("status"),
        Some(&Value::str("no_improvement_at_ceiling"))
    );
    println!(
        "SAWLOG_RETENTION {}",
        String::from_utf8(canonical::encode(retention).unwrap()).unwrap()
    );
    let request = ["--price-for-pv", "Sawlog", "140000", "13000"].map(str::to_owned);
    args.extend(request.clone());
    assert!(run(&[args.as_slice(), &cut].concat()).is_err());
    assert!(run(&args[..args.len() - 1]).is_err());
    assert!(run(&[args.as_slice(), &request].concat()).is_err());
    args.extend(payment);
    let result = run(&args).unwrap();
    for key in ["stands", "harvest_plan", "funded_harvest"] {
        assert_eq!(result.get(key), ordinary.get(key));
    }
    let report = result.get("price_for_pv").unwrap();
    let hit = report.get("minimum").unwrap();
    let miss = report.get("last_miss").unwrap();
    let price = |row: &Value| u64::from_value(row.get("cents_per_ccf").unwrap()).unwrap();
    let first_cut = retention.get("minimum").unwrap();
    assert_eq!(first_cut.get("meets_goal"), Some(&true.to_value()));
    assert_eq!(
        first_cut.get("selected").unwrap().get("removes_product"),
        Some(&true.to_value())
    );
    if price(first_cut) > 0 {
        assert_eq!(
            price(first_cut),
            price(retention.get("last_miss").unwrap()) + 1
        );
    }
    let floor = |row: &Value| {
        i128::from_value(
            row.get("selected")
                .unwrap()
                .get("net_pv_floor_cents")
                .unwrap(),
        )
        .unwrap()
    };
    assert_eq!(price(hit), price(miss) + 1);
    assert!(floor(miss) < 140000 && floor(hit) >= 140000);
    let choice = hit.get("selected").unwrap();
    assert_eq!(choice.get("upfront_cents"), Some(&120_i128.to_value()));
    assert_eq!(
        choice.get("required_opening_cents"),
        Some(&2000_i128.to_value())
    );
    assert_eq!(choice.get("removes_product"), Some(&true.to_value()));
    let feedback = result.get("settlement_feedback").unwrap();
    let revised = feedback.get("updated_price_for_pv").unwrap();
    assert_eq!(
        revised.get("status"),
        Some(&Value::str("no_feasible_plan_at_ceiling"))
    );
    assert_eq!(revised.get("minimum"), Some(&Value::Null));
    println!(
        "SAWLOG_TARGET hit={} floor={} miss={} floor={}",
        price(hit),
        floor(hit),
        price(miss),
        floor(miss)
    );
}

#[test]
fn inventory_value_requires_coverage_and_the_opening_product_quote() {
    let scratch = support::TestDir::new("opening");
    let root = scratch.path().join("demo");
    let base = root.to_str().unwrap();
    execute(&[base.to_owned()]).unwrap();
    let path = scratch.path().join("prices.json");
    let file = path.to_str().unwrap();
    let select = ["--stand".to_owned(), "S1".to_owned()];
    let mark = |args: &[String]| value::inventory_value(base, file, args);
    fs::write(&path, br#"{"cents_per_ccf":{"ChipNSaw":4500}}"#).unwrap();
    assert!(mark(&[]).unwrap_err().contains("incomplete ownership"));
    assert!(mark(&select[..1]).is_err());
    let report = mark(&select).unwrap();
    let valuation = report.get("valuation").unwrap();
    assert_eq!(valuation.get("unit"), Some(&Value::str("USD cents/ac")));
    assert_eq!(valuation.get("total_cents"), Some(&Value::Int(131535)));
    // Two 900 m² stands at 29252.607... cents each. Rounding each
    // stand first would report 58506 cents.
    let second = fixture::mapped_stand(
        "S2",
        report.get("evidence_cut").unwrap(),
        "loblolly:si70:age15:planted",
        10.0,
        2,
    );
    fs::write(
        root.join("forest/stands/S2.json"),
        canonical::encode(&second).unwrap(),
    )
    .unwrap();
    let whole = mark(&[]).unwrap();
    let valuation = whole.get("valuation").unwrap();
    assert_eq!(valuation.get("unit"), Some(&Value::str("USD cents")));
    assert_eq!(valuation.get("total_cents"), Some(&Value::Int(58505)));
    for invalid in [
        r#"{"cents_per_ccf":{"Sawlog":3000}}"#,
        r#"{"cents_per_ccf":{"ChipNSaw":-1}}"#,
        r#"{"cents_per_ccf":{"ChipNSaw":1},"other":0}"#,
    ] {
        fs::write(&path, invalid).unwrap();
        assert!(mark(&select).is_err());
    }
}

#[test]
fn value_the_timber_left_on_each_saved_stand() {
    let scratch = support::TestDir::new("standing");
    let root = scratch.path().join("two-years");
    let base = root.to_str().unwrap();
    execute(&[base.to_owned()]).unwrap();
    let file = scratch.path().join("stock.json");
    let scenario = |quote: u64, args: &[String]| {
        let terms = include_str!("stock_terms.json").replace(
            r#""Biomass":0,"ChipNSaw":4500"#,
            &format!(r#""Biomass":0,"ChipNSaw":{quote}"#),
        );
        fs::write(&file, terms).unwrap();
        value::compare(base, file.to_str().unwrap(), args).unwrap()
    };
    let delta =
        |v: &Value| i128::from_value(v.get("a_minus_b_pv_cents_per_acre").unwrap()).unwrap();
    let low = scenario(0, &[]);
    let mid = scenario(4500, &[]);
    let high = scenario(12000, &[]);
    assert!(delta(&low) > 0 && delta(&high) < 0);
    for arm in ["a", "b"] {
        let first = low.get(arm).unwrap();
        let last = high.get(arm).unwrap();
        assert_eq!(first.get("payments"), last.get("payments"));
        assert_eq!(
            first.get("operating_pv_cents_per_acre"),
            last.get("operating_pv_cents_per_acre")
        );
        assert_ne!(
            first.get("terminal_pv_cents_per_acre"),
            last.get("terminal_pv_cents_per_acre")
        );
    }
    let id = |key| {
        mid.get(key)
            .unwrap()
            .get("column")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned()
    };
    let reversed = scenario(4500, &[id("b"), id("a")]);
    assert_eq!(mid.get("a"), reversed.get("b"));
    assert_eq!(mid.get("b"), reversed.get("a"));
    assert_eq!(delta(&mid), -delta(&reversed));
    assert_eq!(
        [delta(&low), delta(&mid), delta(&high)],
        [35839, -7079, -78609]
    );
    // Independent whole-cent enumeration of the two saved balances.
    for (flag, key, first, last, switch) in [
        ("--stock-price-range", "stock_price_range", "a", "b", 3758),
        ("--price-range", "price_range", "b", "a", 5227u64),
    ] {
        let args = [flag, "ChipNSaw", "0", "12000"].map(str::to_owned);
        let priced = scenario(4500, &args);
        for name in ["a", "b", "terms", "terminal_stock"] {
            assert_eq!(priced.get(name), mid.get(name));
        }
        let bands = priced
            .get(key)
            .unwrap()
            .get("bands")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(bands.len(), 2);
        assert_eq!(bands[0].get("higher_pv"), Some(&Value::str(first)));
        assert_eq!(bands[1].get("higher_pv"), Some(&Value::str(last)));
        for (band, lo, hi) in [(&bands[0], 0, switch - 1), (&bands[1], switch, 12000)] {
            assert_eq!(band.get("low_cents_per_ccf"), Some(&lo.to_value()));
            assert_eq!(band.get("high_cents_per_ccf"), Some(&hi.to_value()));
        }
        eprintln!(
            "Stand {key} {}",
            String::from_utf8(canonical::encode(priced.get(key).unwrap()).unwrap()).unwrap()
        );
    }
    let args = ["--shared-price-range", "ChipNSaw", "4500", "4500"].map(str::to_owned);
    let shared = scenario(0, &args);
    assert_eq!(delta(&shared), delta(&low));
    let band = &shared
        .get("shared_price_range")
        .unwrap()
        .get("bands")
        .unwrap()
        .as_array()
        .unwrap()[0];
    assert_eq!(
        band.get("a_minus_b_at_low_cents_per_acre"),
        Some(&delta(&mid).to_value())
    );
    let spec = include_str!("stock_terms.json");
    for (bad, message) in [
        (
            spec.replace(
                r#""terminal_stock":"#,
                r#""terminal_cents_per_acre":{},"terminal_stock":"#,
            ),
            "exactly one",
        ),
        (
            spec.replace(r#""Biomass":0,"ChipNSaw":4500"#, r#""Biomass":0"#),
            "missing closing stock quote",
        ),
    ] {
        fs::write(&file, bad).unwrap();
        assert!(
            value::compare(base, file.to_str().unwrap(), &[])
                .unwrap_err()
                .contains(message)
        );
    }
    eprintln!(
        "Stand comparison at 0, 4500, 12000 cents per CCF. Difference in cents per acre {:?}",
        [delta(&low), delta(&mid), delta(&high)]
    );
}

#[test]
fn value_saved_rotations_and_change_one_product_quote() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let scratch = support::TestDir::new("stand");
    let root = scratch.path().join("rotations");
    let base = root.to_str().unwrap();
    execute(&[base.to_owned(), "--rotations".into()]).unwrap();
    let terms = manifest.join("examples/forest_stand/terms.json");
    let scenario = |file: &Path| value::compare(base, file.to_str().unwrap(), &[]).unwrap();
    let delta =
        |v: &Value| i128::from_value(v.get("a_minus_b_pv_cents_per_acre").unwrap()).unwrap();
    let first = scenario(&terms);
    for flag in ["--stock-price-range", "--shared-price-range"] {
        let stock_range = [flag, "ChipNSaw", "0", "1"].map(str::to_owned);
        assert!(
            value::compare(base, terms.to_str().unwrap(), &stock_range)
                .unwrap_err()
                .contains("requires terminal_stock")
        );
    }
    // Discount each dated payment at 5%. Rounding each component before
    // adding it would overstate the first total by one cent.
    assert_eq!(delta(&first), 33_359);
    assert_eq!(first, scenario(&terms));
    let higher = root.join("higher.json");
    let text = fs::read_to_string(&terms).unwrap();
    fs::write(
        &higher,
        text.replace("\"ChipNSaw\":4500", "\"ChipNSaw\":12000"),
    )
    .unwrap();
    // The unthinned column sells much more ChipNSaw in year 15.
    assert_eq!(delta(&scenario(&higher)), -80_071);
    let range = ["--price-range", "ChipNSaw", "4500", "12000"].map(str::to_owned);
    let ranged = value::compare(base, terms.to_str().unwrap(), &range).unwrap();
    let rows = ranged
        .get("price_range")
        .unwrap()
        .get("bands")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].get("high_cents_per_ccf"), Some(&Value::Int(6705)));
    assert_eq!(
        rows[0].get("a_minus_b_at_high_cents_per_acre"),
        Some(&Value::str("10"))
    );
    assert_eq!(rows[1].get("low_cents_per_ccf"), Some(&Value::Int(6706)));
    assert_eq!(
        rows[1].get("a_minus_b_at_low_cents_per_acre"),
        Some(&Value::str("-5"))
    );
    assert_eq!(delta(&ranged), delta(&first));
    assert!(first.get("price_range").is_none());
}

#[test]
fn refuse_mismatched_openings_horizons_and_units() {
    let arm = |id, years, unit| {
        obj([
            (
                "basis",
                obj([
                    ("opening", Value::str(id)),
                    ("horizon_y", Value::Int(years)),
                ]),
            ),
            ("opening", Value::Int(500)),
            ("standing", Value::Int(470)),
            ("removals", Value::Int(60)),
            ("standing_plus_removals", Value::Int(530)),
            ("unit", Value::str(unit)),
        ])
    };
    let a = arm("opening-A", 2, "ft3/ac");
    assert!(compare(&a, &a).is_ok());
    for b in [
        arm("opening-B", 2, "ft3/ac"),
        arm("opening-A", 3, "ft3/ac"),
        arm("opening-A", 2, "tons/ac"),
    ] {
        assert!(compare(&a, &b).is_err());
    }
}

#[cfg(test)]
fn stocked_comparison(root: &Path, terms: &Path) -> [String; 5] {
    let base = root.to_str().unwrap();
    fforest_cli::with_test_env(
        &[
            ("FFOREST_STORAGE_EVIDENCE", &"ee".repeat(32)),
            ("FFOREST_LEDGER_CLOCK_US", "1767225601000000"),
        ],
        || {
            execute(&[
                base.into(),
                "--posterior-pair".into(),
                "--with-regimes".into(),
                "--stocked".into(),
            ])
        },
    )
    .unwrap();
    let names = canonical::decode(&fs::read(root.join("regimes.json")).unwrap()).unwrap();
    let name = |key| names.get(key).unwrap().as_str().unwrap().to_string();
    fs::write(terms,br#"{"annual_carry_cents_per_acre":100,"cents_per_ccf":{"ChipNSaw":2800,"Sawlog":6500},"obligation_cents_per_acre":0,"plant_cents_per_tree":0,"rate_bps":500,"terminal_stock":{"cents_per_ccf":{"ChipNSaw":3300,"Sawlog":6100},"non_timber_cents_per_acre":0},"thin_cents_per_acre":0}"#).unwrap();
    [
        "--stand".into(),
        "S1".into(),
        "2y".into(),
        name("harvest"),
        name("hold"),
    ]
}

#[test]
fn posterior_range_keeps_the_fixed_result_and_distinguishes_frequency_from_value() {
    let scratch = support::TestDir::new("stocked-range");
    let root = scratch.path().join("forest-store");
    let terms = scratch.path().join("terms.json");
    let args = stocked_comparison(&root, &terms);
    let read = |extra: &[&str]| {
        let mut options = args.to_vec();
        options.extend(extra.iter().map(|s| s.to_string()));
        value::posterior_comparison(root.to_str().unwrap(), terms.to_str().unwrap(), &options)
    };
    let base = read(&[]).unwrap();
    let ranged = read(&["--price-range", "Sawlog", "6500", "6800"]).unwrap();
    assert!(base.get("price_range").is_none());
    for key in ["basis", "comparison", "terms", "source"] {
        assert_eq!(ranged.get(key), base.get(key));
    }
    let range = ranged.get("price_range").unwrap();
    assert_eq!(range.get("product"), Some(&Value::str("Sawlog")));
    let rows = range.get("bands").unwrap().as_array().unwrap();
    let first = rows.first().unwrap();
    let last = rows.last().unwrap();
    assert_eq!(first.get("higher_mean_pv"), Some(&Value::str("b")));
    assert_eq!(last.get("higher_mean_pv"), Some(&Value::str("a")));
    for end in [first.get("at_low").unwrap(), last.get("at_high").unwrap()] {
        assert_eq!(end.get("a_higher_ppm"), Some(&Value::Int(500_000)));
        assert_eq!(end.get("b_higher_ppm"), Some(&Value::Int(500_000)));
    }
    assert!(read(&["--price-range", "Sawlog", "5", "4"]).is_err());
    assert_eq!(
        read(&[
            "--shared-price-range",
            "Sawlog",
            "0",
            "11",
            "--price-range",
            "Sawlog",
            "0",
            "1"
        ])
        .unwrap_err(),
        "expected one price range, one volume check or one budgeted pair"
    );
    assert!(
        read(&[
            "--price-range",
            "Sawlog",
            "0",
            "1",
            "--check-volume",
            "Sawlog",
            "1000",
            "800000",
            "900000",
            "1000"
        ])
        .is_err()
    );
    assert!(!root.join("forest/columns").exists());
}

#[test]
fn cash_reserve_preserves_the_saved_report_and_checks_dollars_before_discounting() {
    let scratch = support::TestDir::new("cash-reserve");
    let root = scratch.path().join("paired");
    let base = root.to_str().unwrap();
    execute(&[base.to_owned()]).unwrap();
    let file = scratch.path().join("terms.json");
    fs::write(&file, include_str!("stock_terms.json")).unwrap();
    let read = |args: &[&str]| {
        value::compare(
            base,
            file.to_str().unwrap(),
            &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        )
    };
    let saved = read(&[]).unwrap();
    let funded = read(&["--cash-reserve", "0"]).unwrap();
    for arm in ["a", "b"] {
        assert_eq!(saved.get(arm), funded.get(arm));
        let x = funded.get("cash_reserve").unwrap().get(arm).unwrap();
        let signed: i128 = saved
            .get(arm)
            .unwrap()
            .get("payments")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|p| i128::from_value(p.get("cents_per_acre").unwrap()).unwrap())
            .sum();
        assert_eq!(x.get("ending_cents"), Some(&signed.to_value()));
    }
    for bad in ["-1", "1.5", "18446744073709551616"] {
        assert!(read(&["--cash-reserve", bad]).is_err());
    }
    assert!(read(&["--cash-reserve"]).is_err());
}

#[test]
fn posterior_cash_reserve_keeps_the_matched_draws_and_excludes_stock() {
    let scratch = support::TestDir::new("posterior-reserve");
    let root = scratch.path().join("forest-store");
    let terms = scratch.path().join("terms.json");
    let args = stocked_comparison(&root, &terms);
    let read = |extra: &[&str]| {
        let mut options = args.to_vec();
        options.extend(extra.iter().map(|s| s.to_string()));
        value::posterior_comparison(root.to_str().unwrap(), terms.to_str().unwrap(), &options)
    };
    let plain = read(&[]).unwrap();
    let funded = read(&["--cash-reserve", "199"]).unwrap();
    let result = funded.get("comparison").unwrap();
    for key in [
        "a",
        "b",
        "a_minus_b",
        "a_higher_ppm",
        "b_higher_ppm",
        "equal_ppm",
    ] {
        assert_eq!(plain.get("comparison").unwrap().get(key), result.get(key));
    }
    let reserve = result.get("cash_reserve").unwrap();
    let hold = reserve.get("b").unwrap();
    assert_eq!(hold.get("shortfall_ppm").unwrap().as_int(), Some(1_000_000));
    assert_eq!(hold.get("mean_shortfall_cents"), Some(&Value::str("1")));
    assert_eq!(hold.get("p95_required_cents"), Some(&Value::str("200")));
    let covered = read(&["--cash-reserve", "200"]).unwrap();
    let hold = covered
        .get("comparison")
        .unwrap()
        .get("cash_reserve")
        .unwrap()
        .get("b")
        .unwrap();
    assert_eq!(hold.get("any_shortfall"), Some(&Value::Bool(false)));
    assert!(read(&["--cash-reserve", "12", "--check-budget", "0"]).is_err());
    assert!(read(&["--cash-reserve", "-1"]).is_err());
    assert!(!root.join("forest/columns").exists());
}

#[test]
fn volume_check_and_carry_share_one_opening_reserve() {
    let scratch = support::TestDir::new("funded-check");
    let root = scratch.path().join("forest-store");
    let terms = scratch.path().join("terms.json");
    let args = stocked_comparison(&root, &terms);
    let read = |cash: &str, extra: &[&str]| {
        let mut options = args.to_vec();
        options.extend(["--cash-reserve".into(), cash.into()]);
        options.extend(extra.iter().map(|s| s.to_string()));
        value::posterior_comparison(root.to_str().unwrap(), terms.to_str().unwrap(), &options)
    };
    let checks = [
        "--check-budget",
        "1700",
        "--check-volume",
        "Sawlog",
        "1000",
        "950000",
        "700000",
        "100",
        "--check-volume",
        "Sawlog",
        "1000",
        "1000000",
        "1000000",
        "1600",
    ];
    let standalone = read("1900", &[]).unwrap();
    for (cash, opts, winner, gain) in [
        ("1900", &checks[..], "one_then_two_if_positive", "3447"),
        ("1899", &checks[..], "two", "3186"),
        ("1800", &checks[8..], "one", "3186"),
        ("1799", &checks[8..], "none", "0"),
    ] {
        let doc = read(cash, opts).unwrap();
        let comparison = doc.get("comparison").unwrap();
        let plan = comparison.get("funded_volume_plan").unwrap();
        assert_eq!(
            plan.get("best_policies"),
            Some(&Value::Array(vec![Value::str(winner)]))
        );
        assert_eq!(plan.get("best_net_cents"), Some(&Value::str(gain)));
        if cash == "1900" {
            let original = standalone.get("comparison").unwrap();
            assert_eq!(comparison.get("cash_reserve"), original.get("cash_reserve"));
            assert_eq!(comparison.get("a_minus_b"), original.get("a_minus_b"));
        }
    }
    assert!(read("1900", &["--cash-reserve", "1"]).is_err());
    assert!(read("1900", &["--price-range", "Sawlog", "6000", "6800"]).is_err());
    assert!(read("1900", &checks[..13]).is_err());
    assert!(!root.join("forest/columns").exists());
}

#[test]
fn paid_survey_follows_only_the_observed_path() {
    let scratch = support::TestDir::new("paid-survey");
    let root = scratch.path().join("posterior");
    let terms = scratch.path().join("terms.json");
    let args = stocked_comparison(&root, &terms);
    let read = |options: &[&str]| {
        let mut flags = args.to_vec();
        flags.extend(options.iter().map(|s| s.to_string()));
        value::posterior_comparison(root.to_str().unwrap(), terms.to_str().unwrap(), &flags)
    };
    let cash = ["--cash-reserve", "1900"];
    let screen = [
        "--check-volume",
        "Sawlog",
        "1000",
        "950000",
        "700000",
        "100",
    ];
    let exact = [
        "--check-volume",
        "Sawlog",
        "1000",
        "1000000",
        "1000000",
        "1600",
    ];
    let pair = [&cash[..], &["--check-budget", "1700"], &screen, &exact].concat();
    let first = ["--observed", "one", "positive"];
    let second = ["--observed", "two", "negative"];
    let original = read(&pair).unwrap();
    let run = |history: &[&str]| {
        let doc = read(&[&pair[..], history].concat()).unwrap();
        let comparison = doc.get("comparison").unwrap();
        for (key, value) in original.get("comparison").unwrap().as_object().unwrap() {
            assert_eq!(comparison.get(key), Some(value));
        }
        comparison.get("survey_followup").unwrap().clone()
    };
    let report = run(&first);
    assert_eq!(report.get("action"), Some(&Value::str("buy")));
    assert_eq!(report.get("paid_cents"), Some(&Value::str("100")));
    assert_eq!(
        report.get("remaining_cash_cents"),
        Some(&Value::str("1800"))
    );
    let next = report.get("next_check").unwrap();
    assert_eq!(next.get("maximum_fee_cents"), Some(&Value::str("1600")));
    let decision = |row: &Value| row.get("decision").unwrap().get("choice").unwrap().clone();
    let done = run(&[first, second].concat());
    assert_eq!(done, run(&[second, first].concat()));
    assert_eq!(done.get("next_check"), Some(&Value::Null));
    assert_eq!(done.get("paid_cents"), Some(&Value::str("1700")));
    assert_eq!(decision(done.get("stop").unwrap()), Value::str("b"));
    assert_eq!(decision(next.get("negative").unwrap()), Value::str("b"));
    assert_eq!(decision(next.get("positive").unwrap()), Value::str("a"));
    let single = read(&[&cash[..], &exact, &first].concat()).unwrap();
    let after = single
        .get("comparison")
        .unwrap()
        .get("survey_followup")
        .unwrap();
    assert_eq!(decision(after.get("stop").unwrap()), Value::str("a"));
    assert_eq!(after.get("remaining_budget_cents"), Some(&Value::Null));
    assert_eq!(after.get("next_check"), Some(&Value::Null));
    for (options, message) in [
        ([&pair[..], &first, &first].concat(), "duplicate"),
        ([&pair[..], &first[..2]].concat(), "expected --observed"),
        (
            [&pair[..], &["--observed", "two", "maybe"]].concat(),
            "positive or negative",
        ),
        (
            [&pair[..], &["--observed", "three", "negative"]].concat(),
            "supplied check",
        ),
        ([&cash[..], &first].concat(), "supplied check"),
        ([&cash[..], &screen, &second].concat(), "supplied check"),
        ([&screen[..], &first].concat(), "funded survey"),
        (
            [&["--cash-reserve", "99"][..], &screen, &first].concat(),
            "opening cash",
        ),
        (
            [
                &cash[..],
                &["--check-budget", "1699"],
                &screen,
                &exact,
                &first,
                &second,
            ]
            .concat(),
            "survey budget",
        ),
    ] {
        assert!(read(&options).unwrap_err().contains(message), "{options:?}");
    }
    assert!(!root.join("forest/columns").exists());
}

#[test]
fn volume_plan_buys_confirmation_only_after_a_positive_screen() {
    let scratch = support::TestDir::new("stocked-plan");
    let root = scratch.path().join("forest-store");
    let terms = scratch.path().join("terms.json");
    let mut args = stocked_comparison(&root, &terms).to_vec();
    args.extend(
        [
            "--check-budget",
            "1700",
            "--check-volume",
            "Sawlog",
            "1000",
            "950000",
            "700000",
            "100",
            "--check-volume",
            "Sawlog",
            "1000",
            "1000000",
            "1000000",
            "1600",
        ]
        .map(str::to_owned),
    );
    let run = |opts: &[String]| {
        value::posterior_comparison(root.to_str().unwrap(), terms.to_str().unwrap(), opts)
    };
    let report = run(&args).unwrap();
    let plan = report
        .get("comparison")
        .unwrap()
        .get("volume_plan")
        .unwrap();
    let best = "one_then_two_if_positive";
    assert_eq!(
        plan.get("best_policies"),
        Some(&Value::Array(vec![Value::str(best)]))
    );
    let policies = plan.get("policies").unwrap().as_array().unwrap();
    assert_eq!(policies.len(), 8);
    let selected = policies
        .iter()
        .find(|r| r.get("policy") == Some(&Value::str(best)))
        .unwrap();
    assert_eq!(selected.get("maximum_fee_cents"), Some(&Value::str("1700")));
    assert_eq!(
        selected.get("expected_fee_cents"),
        Some(&Value::str("1100"))
    );
    let leaves = selected.get("outcomes").unwrap().as_array().unwrap();
    assert_eq!(leaves.len(), 3);
    assert_eq!(leaves[2].get("two"), Some(&Value::Null));
    assert_eq!(leaves[2].get("fee_cents"), Some(&Value::str("100")));
    for (leaf, choice) in leaves.iter().zip(["a", "b", "b"]) {
        assert_eq!(
            leaf.get("decision").unwrap().get("choice"),
            Some(&Value::str(choice))
        );
    }
    args[6] = "1699".into();
    let less = run(&args).unwrap();
    let limited = less.get("comparison").unwrap().get("volume_plan").unwrap();
    assert_eq!(
        limited.get("best_policies"),
        Some(&Value::Array(vec![Value::str("two")]))
    );
    assert!(run(&args[..13]).is_err());
    args[6] = "-1".into();
    assert!(run(&args).unwrap_err().contains("budget"));
    args[6] = "1700".into();
    args[16] = "1000001".into();
    assert!(run(&args).unwrap_err().contains("accuracy"));
    assert!(!root.join("forest/columns").exists());
}

#[test]
fn stocked_stand_values_a_noisy_check_before_harvest() {
    let scratch = support::TestDir::new("stocked-check");
    let root = scratch.path().join("forest-store");
    let base = root.to_str().unwrap();
    let terms = scratch.path().join("terms.json");
    let mut args = stocked_comparison(&root, &terms).to_vec();
    args.extend(
        [
            "--check-volume",
            "Sawlog",
            "1000",
            "800000",
            "900000",
            "1000",
        ]
        .map(str::to_owned),
    );
    let read = |args: &[String]| value::posterior_comparison(base, terms.to_str().unwrap(), args);
    let report = read(&args).unwrap();
    let validity = report.get("source").unwrap().get("validity").unwrap();
    assert_eq!(validity.get("in"), Some(&Value::Bool(true)));
    let test = report
        .get("comparison")
        .unwrap()
        .get("volume_check")
        .unwrap();
    let pos = test.get("positive").unwrap();
    assert_eq!(pos.get("probability_ppm"), Some(&Value::Int(450_000)));
    assert_eq!(pos.get("choice"), Some(&Value::str("a")));
    assert_eq!(
        test.get("negative").unwrap().get("choice"),
        Some(&Value::str("b"))
    );
    assert_eq!(test.get("without_check"), Some(&Value::str("b")));
    assert_eq!(test.get("net_sign"), Some(&Value::str("positive")));
    assert!(read(&args[..10]).is_err());
    args[10] = "-1".into();
    assert!(read(&args).unwrap_err().contains("nonnegative"));
    assert!(!root.join("forest/columns").exists());
}

#[test]
fn compare_retained_prescriptions_with_one_common_posterior() {
    let scratch = support::TestDir::new("posterior-decisions");
    let root = scratch.path().join("decisions");
    let base = root.to_str().unwrap();
    fforest_cli::with_test_env(
        &[
            ("FFOREST_STORAGE_EVIDENCE", &"ee".repeat(32)),
            ("FFOREST_LEDGER_CLOCK_US", "1767225601000000"),
        ],
        || {
            execute(&[
                base.to_owned(),
                "--posterior-pair".into(),
                "--with-regimes".into(),
            ])
        },
    )
    .unwrap();
    let names = canonical::decode(&fs::read(root.join("regimes.json")).unwrap()).unwrap();
    let name = |key| names.get(key).unwrap().as_str().unwrap().to_string();
    let terms = scratch.path().join("terms.json");
    fs::write(&terms,br#"{"annual_carry_cents_per_acre":100,"cents_per_ccf":{"ChipNSaw":2800,"Sawlog":6500},"obligation_cents_per_acre":0,"plant_cents_per_tree":0,"rate_bps":500,"terminal_stock":{"cents_per_ccf":{"ChipNSaw":3300,"Sawlog":6100},"non_timber_cents_per_acre":0},"thin_cents_per_acre":0}"#).unwrap();
    let compare =
        |args: &[String]| value::posterior_comparison(base, terms.to_str().unwrap(), args);
    let mut args = [
        "--stand".into(),
        "S1".into(),
        "2y".into(),
        name("harvest"),
        name("hold"),
    ];
    let bytes = canonical::encode(&compare(&args).unwrap()).unwrap();
    let report = canonical::decode(&bytes).unwrap();
    let opening = canonical::decode(&fs::read(root.join("example.json")).unwrap()).unwrap();
    let source = report.get("source").unwrap();
    // A cruise at 00:00:01 has missed the 2026 boundary. Keep its actual
    // timestamp in the ledger and project the next opening, 2027-01-01.
    let cut = source.get("evidence_cut").unwrap();
    let at = projection_time(&root, cut).unwrap();
    assert_eq!(at.as_micros(), 1_798_761_600_000_000);
    let meta = source
        .get("payload")
        .unwrap()
        .get("assumptions")
        .unwrap()
        .get("meta")
        .unwrap();
    assert_eq!(
        fforest_growth::state::StandMeta::from_value(meta)
            .unwrap()
            .at,
        at
    );
    for key in [
        "evidence_cut",
        "realization_set",
        "spec_hash",
        "ess",
        "flags",
        "calibration_flag",
    ] {
        assert_eq!(source.get(key).unwrap(), opening.get(key).unwrap(), "{key}");
    }
    assert_eq!(
        source.get("payload").unwrap().get("opening").unwrap(),
        opening.get("payload").unwrap().get("target").unwrap()
    );
    // These low-density lists fall below the supplied basal-area range.
    assert_eq!(
        source.get("validity").unwrap().get("in"),
        Some(&Value::Bool(false))
    );
    let c = report.get("comparison").unwrap();
    assert_eq!(
        c.get("positive_mass_pairs")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        512
    );
    assert_eq!(c.get("a_higher_ppm"), Some(&Value::Int(500_000)));
    assert_eq!(c.get("b_higher_ppm"), Some(&Value::Int(500_000)));
    let spread = c.get("a_minus_b").unwrap();
    assert!(i128::from_value(spread.get("p05_cents").unwrap()).unwrap() < 0);
    assert!(i128::from_value(spread.get("p95_cents").unwrap()).unwrap() > 0);
    args[2] = "1y".into();
    let before = compare(&args).unwrap();
    assert_eq!(
        before.get("comparison").unwrap().get("equal_ppm"),
        Some(&Value::Int(1_000_000))
    );
    args[2] = "201y".into();
    assert!(compare(&args).unwrap_err().contains("horizon"));
    args[2] = "2y".into();
    args[4] = args[3].clone();
    assert!(
        compare(&args)
            .unwrap_err()
            .contains("distinct prescriptions")
    );
    assert!(!root.join("forest/columns").exists());
}
