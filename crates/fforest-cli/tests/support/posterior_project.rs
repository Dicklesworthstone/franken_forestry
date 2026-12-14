//! A retained measured stand stays a distribution through physical projection.
use super::*;
use fforest_core::data_contract::SpeciesCode;
use fforest_core::units::RuleEditionId;
use fforest_growth::inventory::contrast::PhysicalCurrency;
use fforest_growth::state::StockClass;
use fforest_market::regime::{RegenMethod, SIM_EDITION_DEFAULT, WastePolicy};

const CLASS: &str = "loblolly:si70:age15:planted";

fn edit<'a>(value: &'a mut Value, key: &str) -> &'a mut Value {
    let Value::Object(fields) = value else {
        unreachable!()
    };
    &mut fields.iter_mut().find(|(name, _)| name == key).unwrap().1
}

fn projected_document(cut: &Value, record: &Value) -> Value {
    let ordinary = fixture::stand(cut, CLASS, 10.0, 2);
    let mut settings = obj([
        "meta",
        "calendar",
        "class_key",
        "climate_class",
        "member",
        "supports_counterfactual_covariates",
        "rates",
        "validity",
        "survival",
    ]
    .map(|key| (key, ordinary.get(key).unwrap().clone())));
    // The roster names this diameter member. It is not the ordinary fixture's
    // member, and an unrelated member must not silently replace that selection.
    *edit(&mut settings, "member") = Value::str("growth");
    let rates = edit(&mut settings, "rates");
    for key in [
        "dds_in2_5y",
        "height_increment_ft_5y",
        "mortality_probability_5y",
    ] {
        *edit(rates, key) = Value::Int(0);
    }
    let Value::Object(mut fields) = posterior::document(cut, record) else {
        unreachable!()
    };
    fields.push(("projection".into(), settings));
    obj(fields)
}

fn hold() -> RegimeSpec {
    RegimeSpec::new(
        vec![(
            Trigger::Age(40),
            Action::Defer {
                until: Trigger::Age(41),
            },
        )],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Physical(PhysicalCurrency::Cubic),
        Digest32([91; 32]),
    )
    .unwrap()
}

fn harvest() -> RegimeSpec {
    RegimeSpec::new(
        vec![
            (
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 500,
                    stock: StockClass::BareRootCmc,
                },
            ),
            (
                Trigger::Age(17),
                Action::Defer {
                    until: Trigger::Age(19),
                },
            ),
            (
                Trigger::Age(18),
                Action::FinalHarvest {
                    window: AgeWindow::new(18, 40).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(19),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Physical(PhysicalCurrency::Cubic),
        Digest32([92; 32]),
    )
    .unwrap()
}

fn project(dir: &TestDir, cut: &Value, regime: &str, horizon: &str, currency: &str) -> Output {
    let before = store_contents(dir.path());
    let out = process(
        dir,
        &[
            "growth",
            "project",
            "--stand",
            "S1",
            "--cut",
            cut.as_str().unwrap(),
            "--regime",
            regime,
            "--horizon",
            horizon,
            "--currency",
            currency,
        ],
        SIM_WORLD,
    );
    assert!(
        store_contents(dir.path()) == before,
        "projection changed the retained store"
    );
    assert!(
        !dir.path().join("forest/columns").exists(),
        "a read persisted columns"
    );
    out
}

fn payload(report: &Value) -> &Value {
    report.get("payload").unwrap()
}

fn draws(report: &Value) -> &[Value] {
    payload(report).get("draws").unwrap().as_array().unwrap()
}

fn particles(draw: &Value) -> &[Value] {
    draw.get("particles").unwrap().as_array().unwrap()
}

fn number(value: &Value, key: &str) -> f64 {
    f64::from_value(value.get(key).unwrap()).unwrap()
}

fn mean(report: &Value, quantity: &str) -> f64 {
    number(
        payload(report)
            .get("production")
            .unwrap()
            .get(quantity)
            .unwrap(),
        "mean",
    )
}

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-10 * expected.abs().max(1.0),
        "{actual} != {expected}"
    );
}

#[test]
fn process_posterior_projection_keeps_all_paths_and_updates_weighted_production() {
    let dir = TestDir::new("posterior-projection");
    let observed = setup_posterior(&dir);
    let cut = observed.get("evidence_cut").unwrap();
    let ids = records(&observed);
    let regime = stage_regime(&dir, &hold());
    let doc = projected_document(cut, &ids[0]);
    save_prior(&dir, &doc);
    // Additional management assumptions must not change the inventory read.
    let inventory = successful(show_prior(&dir, "tpa,ba,vol"));
    let first = project(&dir, cut, &regime, "2y", "cubic");
    let reopened = project(&dir, cut, &regime, "2y", "cubic");
    assert!(
        first.stdout == reopened.stdout,
        "fresh process changed the projection"
    );
    let report = successful(first);
    assert_eq!(report.get("evidence_cut"), Some(cut));
    assert_eq!(
        report.get("realization_set"),
        inventory.get("realization_set")
    );
    assert_eq!(report.get("spec_hash"), inventory.get("spec_hash"));
    assert_eq!(report.get("ess"), inventory.get("ess"));
    assert_eq!(
        payload(&report).get("opening"),
        payload(&inventory).get("target")
    );
    assert_eq!(payload(&report).get("horizon_y"), Some(&Value::Int(2)));
    assert_eq!(
        payload(&report).get("charged_stand_years"),
        Some(&Value::Int(1024))
    );
    assert_eq!(payload(&report).get("priced"), Some(&Value::Bool(false)));
    let roster = draws(&report);
    assert_eq!(roster.len(), 64);
    let likelihood = (-0.5 * (0.125_f64 / 0.15).powi(2)).exp();
    let saw_share = 1.0 / (1.0 + likelihood);
    let basal = |diameter: f64| std::f64::consts::PI / 576.0 * diameter * diameter;
    for (i, draw) in roster.iter().enumerate() {
        assert_eq!(draw.get("r"), Some(&Value::Int((5 + 2 * i) as i128)));
        let paths = particles(draw);
        assert_eq!(paths.len(), 8);
        let (height, density) = if i.is_multiple_of(2) {
            (60.0, 40.0)
        } else {
            (80.0, 50.0)
        };
        let mut weighted_volume = 0.0;
        let mut weight_sum = 0.0;
        for (j, path) in paths.iter().enumerate() {
            assert_eq!(path.get("particle"), Some(&Value::Int(j as i128)));
            let weight = number(path, "conditional_weight");
            near(
                weight,
                if j < 4 {
                    (1.0 - saw_share) / 4.0
                } else {
                    saw_share / 4.0
                },
            );
            weight_sum += weight;
            let q = path.get("quantities").unwrap();
            let dbh = if j < 4 { 11.875 } else { 12.0 };
            let volume = basal(dbh) * height * density * 0.42;
            near(number(q, "trees_per_acre"), density);
            near(number(q, "basal_area_ft2_ac"), basal(dbh) * density);
            near(number(q, "standing_ft3_ac"), volume);
            near(number(q, "removed_ft3_ac"), 0.0);
            near(number(q, "production_ft3_ac"), volume);
            assert_eq!(
                path.get("step_witnesses")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .len(),
                3
            );
            let by_product = q.get("by_product").unwrap().as_array().unwrap();
            assert_eq!(by_product.len(), 6);
            near(
                number(&by_product[0], "standing_ft3_ac"),
                if j < 4 { 0.0 } else { volume },
            );
            near(
                number(&by_product[1], "standing_ft3_ac"),
                if j < 4 { volume } else { 0.0 },
            );
            weighted_volume += weight * volume;
        }
        near(weight_sum, 1.0);
        near(
            number(draw.get("mean").unwrap(), "standing_ft3_ac"),
            weighted_volume,
        );
    }
    let mean_basal = saw_share * basal(12.0) + (1.0 - saw_share) * basal(11.875);
    let expected = mean_basal * 0.42 * (40.0 * 60.0 + 50.0 * 80.0) / 2.0;
    near(mean(&report, "standing_ft3_ac"), expected);
    near(mean(&report, "production_ft3_ac"), expected);
    near(mean(&report, "removed_ft3_ac"), 0.0);
    let band = payload(&report)
        .get("production")
        .unwrap()
        .get("standing_ft3_ac")
        .unwrap();
    near(number(band, "p05"), basal(11.875) * 60.0 * 40.0 * 0.42);
    near(number(band, "p50"), basal(12.0) * 60.0 * 40.0 * 0.42);
    near(number(band, "p95"), basal(12.0) * 80.0 * 50.0 * 0.42);

    save_prior(&dir, &projected_document(cut, &ids[1]));
    let changed = successful(project(&dir, cut, &regime, "2y", "cubic"));
    assert_eq!(
        changed.get("realization_set"),
        report.get("realization_set")
    );
    assert_ne!(
        payload(&changed).get("receipt_digest"),
        payload(&report).get("receipt_digest")
    );
    assert_eq!(
        particles(&draws(&changed)[0])[0].get("quantities"),
        particles(&roster[0])[0].get("quantities")
    );
    assert!(mean(&changed, "standing_ft3_ac") < expected);
    near(
        mean(&changed, "standing_ft3_ac"),
        (saw_share * basal(11.875) + (1.0 - saw_share) * basal(12.0))
            * 0.42
            * (40.0 * 60.0 + 50.0 * 80.0)
            / 2.0,
    );
    save_prior(&dir, &doc);
    let replayed = successful(project(&dir, cut, &regime, "2y", "cubic"));
    assert!(
        replayed == report,
        "the prior selected observation no longer replays"
    );
}

#[test]
fn process_posterior_projection_applies_the_horizon_to_each_complete_harvest_path() {
    let dir = TestDir::new("posterior-projection-harvest");
    let observed = setup_posterior(&dir);
    let cut = observed.get("evidence_cut").unwrap();
    save_prior(&dir, &projected_document(cut, &records(&observed)[0]));
    let regime = stage_regime(&dir, &harvest());
    let one_year = successful(project(&dir, cut, &regime, "1y", "cubic"));
    let two_years = successful(project(&dir, cut, &regime, "2y", "cubic"));
    assert_eq!(payload(&one_year).get("horizon_y"), Some(&Value::Int(1)));
    assert_eq!(payload(&two_years).get("horizon_y"), Some(&Value::Int(2)));
    assert!(mean(&one_year, "standing_ft3_ac") > 0.0);
    near(mean(&one_year, "removed_ft3_ac"), 0.0);
    near(mean(&two_years, "standing_ft3_ac"), 0.0);
    near(
        mean(&two_years, "removed_ft3_ac"),
        mean(&one_year, "standing_ft3_ac"),
    );
    near(
        mean(&two_years, "production_ft3_ac"),
        mean(&one_year, "production_ft3_ac"),
    );
    for (before, after) in draws(&one_year).iter().zip(draws(&two_years)) {
        assert_eq!(before.get("r"), after.get("r"));
        for (standing, removed) in particles(before).iter().zip(particles(after)) {
            assert_eq!(standing.get("particle"), removed.get("particle"));
            assert_eq!(
                standing.get("conditional_weight"),
                removed.get("conditional_weight")
            );
            let opening = standing.get("quantities").unwrap();
            let closing = removed.get("quantities").unwrap();
            near(number(closing, "standing_ft3_ac"), 0.0);
            near(
                number(closing, "removed_ft3_ac"),
                number(opening, "standing_ft3_ac"),
            );
            assert!(
                removed
                    .get("events")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|event| event
                        .get("action")
                        .is_some_and(|action| action.get("FinalHarvest").is_some()))
            );
        }
    }
}

#[test]
fn process_posterior_projection_requires_declared_compatible_inputs_without_writes() {
    let dir = TestDir::new("posterior-projection-refusals");
    let observed = setup_posterior(&dir);
    let cut = observed.get("evidence_cut").unwrap();
    let record = &records(&observed)[0];
    let regime = stage_regime(&dir, &hold());
    let doc = projected_document(cut, record);
    save_prior(&dir, &posterior::document(cut, record));
    assert_refusal(&project(&dir, cut, &regime, "2y", "cubic"), 218, 8);
    save_prior(&dir, &doc);
    assert_refusal(&project(&dir, cut, &regime, "2y", "tons"), 110, 2);
    let mut wrong = doc.clone();
    *edit(edit(&mut wrong, "projection"), "member") = Value::str("unselected-growth");
    save_prior(&dir, &wrong);
    assert_refusal(&project(&dir, cut, &regime, "2y", "cubic"), 218, 8);
    let mut wrong = doc.clone();
    *edit(&mut wrong, "cut") = Value::str(SIM_HEX);
    save_prior(&dir, &wrong);
    assert_refusal(&project(&dir, cut, &regime, "2y", "cubic"), 218, 8);
    let mut wrong = doc.clone();
    let meta = edit(edit(&mut wrong, "projection"), "meta");
    let mut typed = StandMeta::from_value(meta).unwrap();
    typed.at = typed.at.checked_add_micros(1).unwrap();
    *meta = typed.to_value();
    save_prior(&dir, &wrong);
    assert_refusal(&project(&dir, cut, &regime, "2y", "cubic"), 218, 8);
    save_prior(&dir, &doc);
    successful(project(&dir, cut, &regime, "2y", "cubic"));
}
