//! A mixed opening with one competitor, two tied loblolly diameters, a
//! suppressed loblolly and an exhausted weight. The 40 TPA cut splits a tie.
use super::{control, eco, height, near};
use crate::cards::TreatmentKind;
use crate::families::{DdsChain, FluxAxis, K_BA, StepOverride};
use crate::fit::mfia::{
    DiameterShock, MfiaCycle, MfiaFit, MfiaOpening, SUBPLOT_TPA, SiteIndexFt, SiteTerms,
};
use crate::state::{PackedOrigin, TreeOrigin, TreeRecord, VACANT_REC_ID};
use fforest_core::kernelctl::{KernelStop, WorkBudget};
use fforest_core::lift::det;
use fforest_core::units::Ratio;
use std::collections::BTreeMap;

fn site() -> SiteTerms {
    SiteTerms {
        slope: 0.25,
        slope_cos_aspect: 0.15,
        slope_sin_aspect: -0.2,
        eco: eco("231Ec"),
        water_mm_y: -150.,
    }
}

fn records() -> [TreeRecord; 5] {
    let row = |rec_id, species, dbh_in, ht_ft, tpa, cr_pct| TreeRecord {
        rec_id,
        species,
        dbh_in,
        ht_ft,
        tpa,
        cr_pct,
        origin: PackedOrigin::from_year(TreeOrigin::Natural, 2008).unwrap(),
        damage: 0,
        defect: 0,
    };
    [
        row(7, 131, 8., 45., 90., 25),
        row(3, 110, 16., 80., 20., 50),
        row(2, 131, 12., 70., 30., 40),
        row(5, 131, 12., 50., 10., 35),
        row(8, 131, 42., 150., 0., 0),
    ]
}

#[test]
fn mfia_opening_top_40_ties_other_species_and_zero_weight() {
    let mut rows = records();
    let opening = MfiaOpening::new(&rows, site(), SiteIndexFt(65.)).unwrap();
    rows.reverse();
    assert_eq!(
        MfiaOpening::new(&rows, site(), SiteIndexFt(65.)).unwrap(),
        opening
    );
    let upper = 16. * 16. * 20. * K_BA;
    let middle = upper + 12. * 12. * 40. * K_BA;
    let total = middle + 8. * 8. * 90. * K_BA;
    near(opening.condition().ba_ft2_ac, total, 1e-12);
    // Top 40 is 20 non-pines, 15 of record 2 and 5 of record 5.
    let dominant = (20. * 80. + 15. * 70. + 5. * 50.) / 40.;
    assert_eq!(opening.dominant_height_ft(), Some(dominant));
    let terms = opening.trees().collect::<Vec<_>>();
    assert_eq!(terms.iter().map(|t| t.0).collect::<Vec<_>>(), [2, 5, 7]);
    for ((_, t), (pbal, ht)) in terms
        .into_iter()
        .zip([(upper, 70.), (upper, 50.), (middle, 45.)])
    {
        near(t.pbal_ft2_ac, pbal, 1e-12);
        near(t.relht, ht / dominant, 1e-14);
    }
    let short = MfiaOpening::new(&rows[1..3], site(), SiteIndexFt(65.)).unwrap();
    assert_eq!(short.dominant_height_ft(), Some(65.));
    let empty = MfiaOpening::new(&[], site(), SiteIndexFt(65.)).unwrap();
    assert_eq!(empty.dominant_height_ft(), None);
    assert_eq!(empty.trees().len(), 0);
}

#[test]
fn mfia_opening_invalid_predictors_are_not_imputed() {
    for i in 0..11 {
        let mut rows = records();
        match i {
            0 => rows[0].rec_id = 2,
            1 => rows[0].rec_id = VACANT_REC_ID,
            2 => rows[0].dbh_in = 0.,
            3 => rows[0].ht_ft = 0.,
            4 => rows[1].ht_ft = 0.,
            5 => rows[0].cr_pct = 0,
            6 => rows[1].tpa = f32::NAN,
            7 => rows[1].tpa = -1.,
            8 => rows[1].dbh_in = f32::INFINITY,
            9 => rows[0].species = 0,
            _ => rows[3].cr_pct = 101,
        }
        assert!(
            MfiaOpening::new(&rows, site(), SiteIndexFt(65.)).is_err(),
            "case {i}"
        );
    }
    for i in 0..5 {
        let mut s = site();
        let mut si = 65.;
        match i {
            0 => s.slope_cos_aspect = f64::NAN,
            1 => s.slope = 0.,
            2 => s.water_mm_y = f64::INFINITY,
            3 => si = 0.,
            _ => si = f64::NAN,
        }
        assert!(MfiaOpening::new(&records(), s, SiteIndexFt(si)).is_err());
    }
}

fn inputs() -> (MfiaOpening, BTreeMap<u32, DiameterShock>) {
    let opening = MfiaOpening::new(&records(), site(), SiteIndexFt(65.)).unwrap();
    (
        opening,
        BTreeMap::from([
            (2, DiameterShock(0.75)),
            (5, DiameterShock(-0.5)),
            (7, DiameterShock(0.)),
        ]),
    )
}

fn check_independent_endpoints(fit: &MfiaFit) {
    // Independently expand the selected parameter blocks in the fixed
    // synthetic experiment. Neither the prediction API nor DdsChain
    // computes these reference endpoints.
    let (opening, draws) = inputs();
    let b = fit.params();
    assert_eq!(fit.form().widths(), [5, 8, 4, 2]);
    let cycle = MfiaCycle::new(fit, Ratio::new(3, 4).unwrap()).unwrap();
    let chain = DdsChain { f: 1.1, m: 0.85 };
    let ov = StepOverride {
        mortality_scale: Ratio::new(3, 2).unwrap(),
        accretion_shift: Ratio::new(7, 8).unwrap(),
        ..StepOverride::default()
    };
    let mut ctl = control();
    ctl.budget.stand_years = 15;
    let mut meter = ctl.meter();
    let mut first = [0.; 3];
    let mut maximum: f64 = 0.;
    let ba = K_BA * (16. * 16. * 20. + 12. * 12. * 40. + 8. * 8. * 90.);
    for years in 1..=5 {
        let t = f64::from(years);
        let pred = cycle
            .project(&opening, &draws, years, chain, &ov, &mut meter)
            .unwrap();
        assert_eq!(pred.stems.len(), 3);
        assert_eq!(pred.next.elapsed_y(), years % 5);
        let expected_count = det::exp(b[17] + b[18] * ba) * t * 0.75;
        if years == 5 {
            let add = pred.entrants.unwrap();
            near(add.expected_subplot_count, expected_count, 1e-10);
            assert_eq!(add.tpa_per_tree, SUBPLOT_TPA);
            assert_eq!(add.dbh_in, 5.75);
            assert_eq!(pred.next, cycle);
        } else {
            assert_eq!(pred.entrants, None);
            near(pred.next.pending_count(), expected_count, 1e-10);
        }
        let upper = 16. * 16. * 20. * K_BA;
        for (i, r) in pred.stems.iter().enumerate() {
            let (id, d, cr, pbal) = [
                (2, 12., 0.4, upper),
                (5, 12., 0.35, upper),
                (7, 8., 0.25, upper + K_BA * 12. * 12. * 40.),
            ][i];
            assert_eq!(id, r.rec_id);
            let eta = b[0] + b[1] * det::ln(d) + b[2] * ba + b[3] * 65.;
            let dds = det::exp(eta + det::exp(b[4]) * draws[&id].0) * 1.1 * 0.85 * 0.875;
            let bark = f64::from(0.91_f32);
            let dg = (det::sqrt(d * bark * d * bark + dds) - d * bark) / bark;
            let ht = height(&site(), d + dg) - height(&site(), d);
            let hazard = det::exp(b[13] + b[14] * d * d + b[15] * pbal + b[16] * det::ln(cr));
            let survival = det::exp(-1.5 * hazard * t);
            if years == 1 {
                first[i] = 1. - r.mortality.0;
            }
            for (actual, expected) in [
                (r.dds5.0, dds),
                (r.dbh_increment_in, t / 5. * dg),
                (r.height_increment_ft, t / 5. * ht),
                (1. - r.mortality.0, survival),
                (1. - r.mortality.0, det::pow(first[i], t)),
            ] {
                maximum = maximum.max((actual - expected).abs());
                near(actual, expected, 1e-11);
            }
        }
    }
    assert_eq!(meter.remaining().stand_years, 0);
    println!(
        "MFIA_PROJECT years=1..5 subjects=3 reference_checks=75 max_abs_error={maximum:e} ingrowth_boundary=5"
    );
}

fn check_interventions(fit: &MfiaFit) {
    let (opening, draws) = inputs();
    let cycle = MfiaCycle::new(fit, Ratio::ONE).unwrap();
    let evaluate = |ov: StepOverride| {
        let mut ctl = control();
        ctl.budget.stand_years = 5;
        cycle
            .project(
                &opening,
                &draws,
                5,
                DdsChain::default(),
                &ov,
                &mut ctl.meter(),
            )
            .unwrap()
    };
    let base = evaluate(StepOverride::default());
    for axis in FluxAxis::ALL {
        let out = evaluate(StepOverride {
            neutralize: Some(axis),
            response_at: vec![(TreatmentKind::Thin, Ratio::ZERO)],
            ..StepOverride::default()
        });
        let mut expected = base.clone();
        match axis {
            FluxAxis::DiameterGrowth => {
                for r in &mut expected.stems {
                    r.dds5.0 = 0.;
                    r.dbh_increment_in = 0.;
                    r.height_increment_ft = 0.;
                }
            }
            FluxAxis::HeightGrowth => {
                for r in &mut expected.stems {
                    r.height_increment_ft = 0.;
                }
            }
            FluxAxis::BackgroundMortality => {
                for r in &mut expected.stems {
                    r.mortality.0 = 0.;
                }
            }
            FluxAxis::Ingrowth => expected.entrants = None,
            _ => {}
        }
        assert_eq!(out, expected);
    }
    let mut ctl = control();
    ctl.budget.stand_years = 12;
    let mut meter = ctl.meter();
    let chain = DdsChain::default();
    let ov = StepOverride::default();
    let start = cycle
        .project(&opening, &draws, 2, chain, &ov, &mut meter)
        .unwrap();
    assert!(start.entrants.is_none());
    let resumed = start
        .next
        .project(&opening, &draws, 3, chain, &ov, &mut meter)
        .unwrap();
    near(
        resumed.entrants.unwrap().expected_subplot_count,
        base.entrants.unwrap().expected_subplot_count,
        1e-12,
    );
    let mut changed = records();
    changed[0].tpa = 15.;
    let after = MfiaOpening::new(&changed, site(), SiteIndexFt(65.)).unwrap();
    let end = start
        .next
        .project(&after, &draws, 3, chain, &ov, &mut meter)
        .unwrap();
    let rate =
        |o: &MfiaOpening| det::exp(fit.params()[17] + fit.params()[18] * o.condition().ba_ft2_ac);
    let count = end.entrants.unwrap().expected_subplot_count;
    near(count, rate(&opening) * 2. + rate(&after) * 3., 1e-12);
    assert!(count > rate(&after) * 5. && count < rate(&opening) * 5.);
    let off = StepOverride {
        neutralize: Some(FluxAxis::Ingrowth),
        ..ov.clone()
    };
    let muted = start
        .next
        .project(&after, &draws, 3, chain, &off, &mut meter)
        .unwrap();
    assert_eq!(muted.entrants, None);
    assert_eq!(muted.next, cycle);
    println!(
        "MFIA_PROJECT neutral_axes=14 split_y=2+3 mixed_mean={count} initial_only={} final_only={}",
        rate(&opening) * 5.,
        rate(&after) * 5.
    );
}

fn check_refusals(fit: &MfiaFit) {
    let (opening, draws) = inputs();
    for p in [
        Ratio::ZERO,
        Ratio::new(-1, 2).unwrap(),
        Ratio::new(3, 2).unwrap(),
    ] {
        assert!(MfiaCycle::new(fit, p).is_err());
    }
    let cycle = MfiaCycle::new(fit, Ratio::ONE).unwrap();
    let mut ctl = control();
    ctl.budget = WorkBudget::ZERO;
    let ov = StepOverride::default();
    let chain = DdsChain::default();
    assert!(matches!(
        cycle.project(&opening, &draws, 2, chain, &ov, &mut ctl.meter()),
        Err(KernelStop::BudgetExhausted { at_step: 0 })
    ));
    ctl.budget.stand_years = 5;
    let start = cycle
        .project(&opening, &draws, 2, chain, &ov, &mut ctl.meter())
        .unwrap();
    for i in 0..11 {
        let mut d = draws.clone();
        let mut ov = ov.clone();
        let mut c = chain;
        let mut y = 3;
        match i {
            0 => y = 0,
            1 => y = 4,
            2 => {
                d.remove(&7);
            }
            3 => {
                d.remove(&5);
                d.insert(3, DiameterShock(0.));
            }
            4 => {
                d.insert(2, DiameterShock(f64::NAN));
            }
            5 => {
                d.insert(7, DiameterShock(f64::MAX));
            }
            6 => ov.mortality_scale = Ratio::new(-1, 1).unwrap(),
            7 => ov.accretion_shift = Ratio::new(-1, 1).unwrap(),
            8 => c.m = f64::INFINITY,
            9 => c.f = -1.,
            _ => c.m = f64::MAX,
        }
        assert!(
            matches!(
                start
                    .next
                    .project(&opening, &d, y, c, &ov, &mut ctl.meter()),
                Err(KernelStop::Refused(_))
            ),
            "case {i}"
        );
    }
    assert_eq!(start.next.elapsed_y(), 2);
    assert_eq!(cycle.elapsed_y(), 0);
    println!("MFIA_PROJECT invalid_shares=3 invalid_step_inputs=11 exhausted_budget=1");
}

pub(super) fn check_fit(fit: &MfiaFit) {
    check_independent_endpoints(fit);
    check_interventions(fit);
    check_refusals(fit);
}
