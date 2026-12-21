//! Paired synthetic selection diagnostic, separate from every promotion gate.
//! Seeds, cases and estimands were specified before the runs in planning/TODO.md.
use super::{control, survival};
use crate::fit::math::normal_inv;
use crate::fit::mfia::linear::{self, Observation, Response};
use crate::fit::mfia::terms::Predictors;
use crate::fit::mfia::{MfiaDesign, Regression, Selection, Term, TreeTerms};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::kernelctl::KernelStop;
use fforest_core::lift::det;
use fforest_core::rand::draw_u64;

#[derive(Clone, Copy, Debug)]
enum Case {
    Null,
    Crown,
    County,
}

fn sample(seed: u64, first_county: u32, case: Case) -> (MfiaDesign, Vec<f64>) {
    let normal = |tile, i| {
        let mut key = control().seed;
        key.seed = seed;
        key.tile = tile;
        normal_inv(((draw_u64(&key, i) >> 12) as f64 + 0.5) / 4_503_599_627_370_496.)
    };
    let (mut design, truth) = survival::events(seed, first_county, |county, ln_cr| match case {
        Case::Null => 0.,
        Case::Crown => -0.55 * (ln_cr - det::ln(0.5)),
        Case::County => 0.65 * normal(25, u64::from(county)) - 0.65 * 0.65 / 2.,
    });
    // Match the opening measurements in the four-equation experiment.
    for (i, row) in design.stems.iter_mut().enumerate() {
        row.initial_dbh_in =
            ((row.initial_dbh_in + 0.12 * normal(24, 4 * i as u64)) * 10.).round() / 10.;
        row.final_dbh_in = None;
    }
    (design, truth)
}

fn fixed(d: &MfiaDesign) -> Result<Regression, KernelStop> {
    let rows: Vec<_> = d
        .stems
        .iter()
        .map(|s| Observation {
            id: s.id,
            input: Predictors::Tree(TreeTerms::from(s)),
            response: Response::Mortality {
                years: s.remper_y,
                censoring: s.censoring,
            },
            stems: 1,
        })
        .collect();
    let terms = [Term::DiameterSquared, Term::LargerBasalArea];
    Ok(linear::fit(&rows, &terms, &mut control().meter())?.0)
}

fn path(sel: &Selection) -> Value {
    let steps = sel
        .path
        .iter()
        .map(|p| {
            Value::Array(vec![
                p.added.map(|t| format!("{t:?}")).to_value(),
                p.mean_nll.to_value(),
                p.paired_county_se.to_value(),
            ])
        })
        .collect();
    obj([
        ("minimum", Value::Int(sel.minimum as i128)),
        ("selected", Value::Int(sel.selected as i128)),
        ("steps", Value::Array(steps)),
    ])
}

fn score(fit: &Regression, held: &MfiaDesign, truth: &[f64]) -> Value {
    assert_eq!(fit.covariance.clusters, 40);
    assert_eq!(fit.observations, 1920);
    assert_eq!(held.stems.len(), truth.len());
    assert_eq!(truth.len(), 1920);
    let risk = |eta: f64| -det::expm1(-5. * det::exp(eta));
    let mut bins = [[0.; 4]; 5];
    for (s, &eta) in held.stems.iter().zip(truth) {
        let x = Predictors::Tree(TreeTerms::from(s));
        let p = risk(fit.linear(x).unwrap());
        let q = risk(eta);
        assert!((0.0..=1.0).contains(&p) && (0.0..=1.0).contains(&q));
        let bin = &mut bins[((5. * p) as usize).min(4)];
        bin[0] += 1.;
        bin[1] += p;
        bin[2] += q;
        bin[3] += (p - q) * (p - q);
    }
    let cov = &fit.covariance;
    assert_eq!(fit.coefficients.len(), cov.dim);
    let se: Vec<_> = (0..cov.dim)
        .map(|i| det::sqrt(cov.entries[i * (cov.dim + 1)]))
        .collect();
    let terms: Vec<_> = fit.columns.terms.iter().map(|t| format!("{t:?}")).collect();
    obj([
        ("terms", terms.to_value()),
        ("indicators", fit.columns.eco.indicators.to_value()),
        ("beta", fit.coefficients.to_value()),
        ("se", se.to_value()),
        (
            "bins",
            Value::Array(bins.iter().map(|b| b.to_vec().to_value()).collect()),
        ),
    ])
}

fn failure(stop: KernelStop) -> Value {
    obj([("failure", Value::Str(format!("{stop:?}")))])
}

fn trial(seed: u64, case: Case) -> Value {
    let train = sample(seed, 0, case).0;
    let fitted = train.fit_mortality(&control());
    let anchor = fixed(&train);
    // Only after both fits are final do we draw any evaluation data.
    let (held, truth) = sample(seed + 1000, 40, case);
    let selected = match fitted {
        Ok(m) => obj([
            ("path", path(m.selection())),
            ("model", score(m.fit(), &held, &truth)),
        ]),
        Err(stop) => failure(stop),
    };
    obj([
        ("case", Value::Str(format!("{case:?}"))),
        ("train_seed", seed.to_value()),
        ("eval_seed", (seed + 1000).to_value()),
        ("selection", selected),
        (
            "fixed",
            match anchor {
                Ok(ref m) => score(m, &held, &truth),
                Err(stop) => failure(stop),
            },
        ),
    ])
}

#[test]
fn mfia_selection_design_has_new_counties_paired_inputs_and_distinct_risks() {
    let train = sample(124, 0, Case::Null);
    let panel = crate::fit::mfia::diameter::tests::panel();
    for (r, s) in train.0.stems.iter().zip(&panel.stems) {
        assert_eq!(r.id, s.id);
        assert_eq!(r.initial_dbh_in, s.initial_dbh_in);
        assert_eq!(r.censoring, s.censoring);
    }
    let (held, baseline) = sample(1124, 40, Case::Null);
    let (crown, crown_eta) = sample(1124, 40, Case::Crown);
    let (county, county_eta) = sample(1124, 40, Case::County);
    let labels: std::collections::BTreeSet<_> = train.0.stems.iter().map(|s| s.id.county).collect();
    assert_eq!(labels.len(), 40);
    for (i, row) in held.stems.iter().enumerate() {
        assert!(!labels.contains(&row.id.county));
        for d in [&crown, &county] {
            assert_eq!(TreeTerms::from(row), TreeTerms::from(&d.stems[i]));
        }
        let diff = crown_eta[i] - baseline[i];
        assert_eq!(diff > 0., row.ln_crown_fraction < det::ln(0.5));
        let j = i - i % 48;
        super::near(
            county_eta[i] - baseline[i],
            county_eta[j] - baseline[j],
            2e-15,
        );
    }
    let fit = fixed(&train.0).unwrap();
    let report = score(&fit, &held, &baseline);
    let bytes = canonical::encode(&report).unwrap();
    assert_eq!(
        canonical::encode(&canonical::decode(&bytes).unwrap()).unwrap(),
        bytes
    );
}

#[test]
#[ignore = "300 five-fold selection paths on paired synthetic panels"]
fn mfia_mortality_selection_stress() {
    for seed in 78000..78100 {
        for case in [Case::Null, Case::Crown, Case::County] {
            let bytes = canonical::encode(&trial(seed, case)).unwrap();
            for (i, chunk) in bytes.chunks(256).enumerate() {
                println!(
                    "MFIA_TRIAL {seed} {case:?} {i} {}",
                    std::str::from_utf8(chunk).unwrap()
                );
            }
        }
    }
}
