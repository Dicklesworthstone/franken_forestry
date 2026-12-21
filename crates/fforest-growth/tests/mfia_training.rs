//! Exercise the model directly without a dependency on the quarantine workspace.
#[path = "mfia_training/lineage.rs"]
mod lineage;

use fforest_core::data_contract::{CensoringRecord, DbhProtocol, SpeciesCode};
use fforest_core::data_contract::{
    EcoUnitCode, FiaHoldoutManifest, FiaPairCorpus, FiaPairRow, FiaTreeStatus,
};
use fforest_core::refusal::REF_113;
use fforest_core::refusal::{REF_218, REF_257, REF_717};
use fforest_core::units::UnknownWhy;
use fforest_core::units::{Known, Ratio};
use fforest_growth::fit::mfia::{
    Baseline, ConditionShare, ExposureYears, MfiaDesign, PlotBasis, PreviousCondition,
    PreviousVisit, Publication,
};
use fforest_growth::inventory::obs::DbhIn;
use std::collections::BTreeMap;
use std::f64::consts::PI;

fn input() -> (FiaPairCorpus, FiaHoldoutManifest, Vec<Publication>) {
    let train = FiaPairCorpus::from_p8(include_bytes!(
        "../../../ingest/crates/fforest-ingest/tests/golden/fiapair/train.p8"
    ))
    .unwrap();
    let held = FiaHoldoutManifest::from_p8(include_bytes!(
        "../../../ingest/crates/fforest-ingest/tests/golden/fiapair/manifest.p8"
    ))
    .unwrap();
    let dates = train
        .evalids
        .iter()
        .map(|&(state, kind, id)| Publication {
            state,
            kind,
            id,
            published: train.as_of,
        })
        .collect();
    (train, held, dates)
}

// The invented panel deliberately has the same forest type and one
// half-sampled subplot at both visits. Supply a distinct prior slope.
fn previous(row: &FiaPairRow) -> PreviousVisit {
    let mut prior = row.conds[0].clone();
    prior.slope_pct = Known::Is(25);
    prior.trtcd = [0; 3];
    PreviousVisit {
        year: row.prev_meas_year,
        eco: Known::Is(EcoUnitCode("231Ec".into())),
        conditions: vec![PreviousCondition {
            row: prior,
            sampled: BTreeMap::from([(PlotBasis::Subplot, Ratio::new(1, 2).unwrap())]),
        }],
        previous_by_current: BTreeMap::from([(1, Some(1))]),
        initial_basis: row
            .stems
            .iter()
            .map(|t| (t.status != FiaTreeStatus::Ingrowth).then_some(PlotBasis::Subplot))
            .collect(),
    }
}

fn inputs(train: &FiaPairCorpus) -> Vec<Baseline> {
    train
        .pairs
        .iter()
        .map(|row| Baseline::bind(row, previous(row)).unwrap())
        .collect()
}

#[test]
fn mfia_training_cut_as_of() {
    let (train, held, dates) = input();
    let initial = inputs(&train);
    let fit = MfiaDesign::build(&train, &held, &dates, &initial).unwrap();
    assert_eq!(fit.ingrowth()[0].terms.site.slope, 0.25);
    for change in 0..5 {
        let mut edited = dates.clone();
        match change {
            0 => edited[0].published = train.as_of.checked_add_micros(1).unwrap(),
            1 => {
                edited.pop();
            }
            2 => edited[1] = edited[0],
            3 => edited[0].id += 1000,
            _ => edited[0].state.0 = *b"MS",
        }
        assert_eq!(
            MfiaDesign::build(&train, &held, &edited, &initial)
                .unwrap_err()
                .code(),
            REF_257
        );
    }
}

#[test]
fn mfia_no_holdout_pair_in_training() {
    let (mut train, held, dates) = input();
    let original = inputs(&train);
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &original)
            .unwrap()
            .growth()
            .count(),
        2
    );
    train.pairs[0].lineage = held.entries[0].lineage;
    // Lineage checks precede even validation of the aligned companion data.
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &[])
            .unwrap_err()
            .code(),
        REF_717
    );
}

#[test]
fn mfia_previous_inputs_are_bound_to_row_and_order() {
    let (mut train, held, dates) = input();
    let mut initial = inputs(&train);
    let expected = MfiaDesign::build(&train, &held, &dates, &initial).unwrap();
    initial.reverse();
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &initial).unwrap(),
        expected
    );
    train.pairs.reverse();
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &initial).unwrap(),
        expected
    );
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &initial[..1])
            .unwrap_err()
            .code(),
        REF_218
    );
    train.pairs[1].stems.reverse();
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &initial)
            .unwrap_err()
            .code(),
        REF_218
    );
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &inputs(&train)).unwrap(),
        expected
    );
}

#[test]
fn mfia_bad_links_and_sampling_denominators_are_not_zeros() {
    let (train, held, dates) = input();
    for change in 0..9 {
        let row = &train.pairs[0];
        let mut prior = previous(row);
        let c = &mut prior.conditions[0];
        match change {
            0 => c.sampled.clear(),
            1 => {
                c.sampled.insert(PlotBasis::Subplot, Ratio::ZERO);
            }
            2 => {
                c.sampled.insert(PlotBasis::Subplot, Ratio::ONE);
            }
            3 => c.row.condprop = Ratio::new(3, 2).unwrap(),
            4 => prior.previous_by_current.clear(),
            5 => {
                prior.previous_by_current.insert(1, Some(2));
            }
            6 => {
                prior.previous_by_current.insert(1, None);
            }
            7 => prior.initial_basis.fill(None),
            _ => c.row.stdorgcd = 0,
        }
        let mut initial = inputs(&train);
        initial[0] = Baseline::bind(row, prior).unwrap();
        assert_eq!(
            MfiaDesign::build(&train, &held, &dates, &initial)
                .unwrap_err()
                .code(),
            REF_218,
            "{change}"
        );
    }
}

#[test]
fn mfia_companion_must_have_previous_year_and_one_slot_per_stem() {
    let (train, _, _) = input();
    let row = &train.pairs[0];
    let mut wrong = previous(row);
    wrong.year = row.meas_year;
    assert_eq!(Baseline::bind(row, wrong).err().unwrap().code(), REF_218);
    let mut short = previous(row);
    short.initial_basis.pop();
    assert_eq!(Baseline::bind(row, short).err().unwrap().code(), REF_218);
}

fn with_prior(
    train: &FiaPairCorpus,
    held: &FiaHoldoutManifest,
    dates: &[Publication],
    edit: impl Fn(&FiaPairRow, &mut PreviousVisit),
) -> MfiaDesign {
    let aligned: Vec<_> = train
        .pairs
        .iter()
        .map(|row| {
            let mut prior = previous(row);
            edit(row, &mut prior);
            Baseline::bind(row, prior).unwrap()
        })
        .collect();
    MfiaDesign::build(train, held, dates, &aligned).unwrap()
}

#[test]
fn mfia_nonpositive_increments_kept() {
    let (train, held, dates) = input();
    let model = with_prior(&train, &held, &dates, |_, _| {});
    assert_eq!(
        model
            .growth()
            .map(|t| t.final_dbh_in.unwrap() - t.initial_dbh_in)
            .collect::<Vec<_>>(),
        [0.0, -0.5]
    );
    assert_eq!(model.support().nonpositive_increments, 2);
    assert_eq!(model.support().missing_status, 1);
    assert_eq!(model.initial_range_in(), Some((6., 11.)));
    assert_eq!(model.mortality().len(), 5);
    let roster = model
        .mortality()
        .iter()
        .map(|t| t.censoring)
        .collect::<Vec<_>>();
    assert!(roster.contains(&CensoringRecord::TimedRemoval {
        removal_y: Ratio::ONE
    }));
    assert!(roster.contains(&CensoringRecord::UntimedRemoval));
    assert!(
        roster
            .iter()
            .any(|x| matches!(x, CensoringRecord::IntervalDetected { .. }))
    );
    assert_eq!(
        model
            .ingrowth()
            .iter()
            .map(|x| (x.count, x.exposure_y))
            .collect::<Vec<_>>(),
        [(1, 2.5), (0, 2.5)]
    );
    assert_eq!(model.median_entrant_dbh_in(), Some(5.0));
    assert_eq!(model.heights().len(), 5);
    assert_eq!(model.heights().iter().filter(|x| x.site_tree).count(), 2);
}

#[test]
fn mfia_population_filter() {
    let (mut train, held, dates) = input();
    let original = inputs(&train);
    let expected = MfiaDesign::build(&train, &held, &dates, &original).unwrap();
    let row = &mut train.pairs[1];
    let mut prior = previous(row);
    row.conds[0].fortypcd = 999;
    row.conds[0].stdorgcd = 0;
    row.conds[0].site_trees.clear();
    row.conds[0].si_ft = Known::Unknown(UnknownWhy::Unrecorded);
    row.eco_unit = Known::Unknown(UnknownWhy::Unrecorded);
    let mut second = row.conds[0].clone();
    second.cond_id = 2;
    second.stdorgcd = 1;
    second.fortypcd = 161;
    row.conds.push(second);
    let mut tree = row.stems[0].clone();
    tree.cond_id = 2;
    row.stems.push(tree);
    let mut other = prior.conditions[0].clone();
    other.row.cond_id = 2;
    other.row.stdorgcd = 0;
    prior.conditions.push(other);
    prior.previous_by_current.insert(2, Some(2));
    prior.initial_basis.push(Some(PlotBasis::Subplot));
    let initial = [
        Baseline::bind(row, prior).unwrap(),
        original.into_iter().next().unwrap(),
    ];
    let actual = MfiaDesign::build(&train, &held, &dates, &initial).unwrap();
    assert_eq!(actual.mortality(), expected.mortality());
    assert_eq!(actual.heights(), expected.heights());
    assert_eq!(actual.ingrowth(), expected.ingrowth());
    assert_eq!(actual.support().previous_conditions, 3);
    assert_eq!(actual.support().eligible_conditions, 2);
}

fn mixed_prior(row: &FiaPairRow, prior: &mut PreviousVisit) {
    if row.county.as_str() != "48001" {
        return;
    }
    prior.conditions[0].row.slope_pct = Known::Is(20);
    prior.conditions[0].row.aspect_deg = Known::Is(60);
    prior.conditions[0]
        .sampled
        .insert(PlotBasis::Macroplot, Ratio::new(1, 4).unwrap());
    for (s, b) in row.stems.iter().zip(&mut prior.initial_basis) {
        if s.prev_dbh.as_ref().unwrap().v == 15. {
            *b = Some(PlotBasis::Macroplot);
        }
    }
}

#[test]
fn mfia_term_definitions() {
    let (mut train, held, dates) = input();
    let tx = &mut train.pairs[1];
    // 20 large trees per acre at 90 ft and 40 tied trees at a weighted
    // height of (10*60 + 30*80)/40 = 75 ft. Top-40 mean = 82.5 ft.
    tx.stems[0].tpa.v = 5.;
    tx.stems[0].condition_ba.v = 8500. * PI / 576.;
    let Known::Is(ht) = &mut tx.stems[0].prev_ht else {
        unreachable!()
    };
    ht.v = 60.;
    for (diameter, height, tpa) in [(15., 90., 5.), (10., 80., 15.)] {
        let mut tree = tx.stems[0].clone();
        tree.species = SpeciesCode(316);
        tree.prev_dbh.as_mut().unwrap().v = diameter;
        let Known::Is(h) = &mut tree.prev_ht else {
            unreachable!()
        };
        h.v = height;
        tree.tpa.v = tpa;
        tx.stems.push(tree);
    }
    let model = with_prior(&train, &held, &dates, mixed_prior);
    assert_eq!(model.support().initial_all_species, 8);
    assert_eq!(model.support().initial_loblolly, 6);
    assert_eq!(model.mortality().len(), 5);
    let tx = model
        .growth()
        .find(|x| x.id.county.as_str() == "48001")
        .unwrap();
    assert_eq!(tx.condition.si_ft, 70.);
    assert!((tx.condition.ba_ft2_ac - 8500. * PI / 576.).abs() < 1e-12);
    assert!((tx.pbal_ft2_ac - 4500. * PI / 576.).abs() < 1e-12);
    assert!((tx.relht - 60. / 82.5).abs() < 1e-14);
    assert!((tx.ln_crown_fraction - 0.4_f64.ln()).abs() < 1e-14);
    let site = &tx.condition.site;
    assert_eq!(site.slope, 0.20);
    assert!((site.slope_cos_aspect - 0.1).abs() < 1e-14);
    assert!((site.slope_sin_aspect - 0.1 * 3_f64.sqrt()).abs() < 1e-14);
    assert!((site.water_mm_y - (365. - 6.68477)).abs() < 5e-6);
    assert_eq!(site.eco, Some(EcoUnitCode("231Ec".into())));
    train.pairs[1].stems.reverse();
    assert_eq!(with_prior(&train, &held, &dates, mixed_prior), model);
    train.pairs[1].stems[1].prev_ht = Known::Unknown(UnknownWhy::Unrecorded);
    let gap = with_prior(&train, &held, &dates, mixed_prior);
    assert_eq!(gap.support().excluded_mortality, 1);
    assert_eq!(gap.support().excluded_growth, 1);
    assert_eq!(gap.ingrowth(), model.ingrowth());
}

#[test]
fn mfia_split_uses_prior_area_once_and_excludes_new_conditions() {
    let (mut train, held, dates) = input();
    let row = &mut train.pairs[0];
    for i in [2, 3] {
        let mut child = row.conds[0].clone();
        child.cond_id = i;
        child.condprop = Ratio::new(1, 4).unwrap();
        row.conds.push(child);
        let mut tree = row
            .stems
            .iter()
            .find(|s| s.status == FiaTreeStatus::Ingrowth)
            .unwrap()
            .clone();
        tree.cond_id = i;
        let Known::Is(d) = &mut tree.dbh else {
            unreachable!()
        };
        d.v = 9.;
        row.stems.push(tree);
    }
    let model = with_prior(&train, &held, &dates, |row, p| {
        if row.conds.len() > 1 {
            p.previous_by_current.insert(2, Some(1));
            p.previous_by_current.insert(3, None);
        }
    });
    assert_eq!(model.ingrowth().len(), 2);
    assert_eq!(model.ingrowth()[0].exposure_y, 2.5);
    assert_eq!(model.ingrowth()[0].count, 2);
    assert_eq!(model.median_entrant_dbh_in(), Some(7.));
    assert_eq!(model.support().new_conditions, 1);
    assert_eq!(model.heights().iter().filter(|x| x.site_tree).count(), 2);
}

#[test]
fn mfia_unknowns_stay_out_of_their_own_selection_rosters() {
    let (mut train, held, dates) = input();
    let flat = |_: &FiaPairRow, p: &mut PreviousVisit| {
        p.eco = Known::Unknown(UnknownWhy::NoCrosswalkRow);
        p.conditions[0].row.slope_pct = Known::Is(0);
        p.conditions[0].row.aspect_deg = Known::Unknown(UnknownWhy::Unrecorded);
    };
    let known = with_prior(&train, &held, &dates, flat);
    let site = &known.ingrowth()[1].terms.site;
    assert_eq!(site.eco, None);
    assert_eq!((site.slope_cos_aspect, site.slope_sin_aspect), (0., 0.));
    train.pairs[1].stems[0].prev_cr_pct = Known::Is(0);
    let gap = with_prior(&train, &held, &dates, flat);
    assert_eq!(gap.growth().count(), 1);
    assert_eq!(gap.heights(), known.heights());
    assert_eq!(gap.ingrowth(), known.ingrowth());
    let gap = with_prior(&train, &held, &dates, |row, p| {
        flat(row, p);
        p.conditions[0].row.si_ft = Known::Unknown(UnknownWhy::Unrecorded);
    });
    assert_eq!(gap.support().excluded_ingrowth_conditions, 2);
    assert_eq!(gap.heights(), known.heights());
    for row in &mut train.pairs {
        row.water_mm_y = Known::Unknown(UnknownWhy::Unrecorded);
    }
    let empty = with_prior(&train, &held, &dates, flat);
    assert!(
        empty.heights().is_empty() && empty.mortality().is_empty() && empty.ingrowth().is_empty()
    );
    assert_eq!(empty.support().excluded_mortality, 5);
    assert_eq!(empty.support().missing_status, 1);
    assert_eq!(empty.support().excluded_growth, 2);
    assert_eq!(empty.support().excluded_ingrowth_conditions, 2);
    assert_eq!(empty.support().excluded_heights, 5);
    assert_eq!(empty.median_entrant_dbh_in(), None);
}

#[test]
fn mfia_unmapped_dbh_protocol_refuses_before_competition() {
    let (mut train, held, dates) = input();
    train.pairs[1].stems[0].meas_protocol.dbh_protocol = DbhProtocol::BcBreastHeight1_3m;
    assert_eq!(
        MfiaDesign::build(&train, &held, &dates, &inputs(&train))
            .unwrap_err()
            .code(),
        REF_113
    );
}

/// Move an invented panel through the public S0 reader and the K1 design
/// builder, including counts of zero and independent prior condition links.
#[test]
fn mfia_models_from_p8_replay_after_pair_and_stem_permutations() {
    use fforest_core::ids::{Digest32, Fips};
    use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
    use fforest_core::lift::det;
    use fforest_core::rand::{PhiloxKey, draw_u64};
    use fforest_growth::fit::mfia::Term;
    let (mut train, held, dates) = input();
    let ctl = KernelCtl {
        seed: PhiloxKey {
            seed: 2871,
            kernel: 1001,
            tile: 0,
        },
        now: train.as_of,
        budget: WorkBudget {
            stand_years: 0,
            solver_iters: 20_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    };
    let reference = train.pairs[0].clone();
    let live = reference
        .stems
        .iter()
        .find(|s| s.status == FiaTreeStatus::Survivor)
        .unwrap();
    let entrant = reference
        .stems
        .iter()
        .find(|s| s.status == FiaTreeStatus::Ingrowth)
        .unwrap();
    let mut aligned = Vec::new();
    train.pairs.clear();
    for i in 0..40_u32 {
        for j in 0..4_u32 {
            let mut row = reference.clone();
            let index = (4 * i + j).to_le_bytes();
            row.id = Digest32::derive("test.plot", &index);
            row.lineage = Digest32::derive("test.lineage", &index);
            row.county = Fips::new(&format!("48{:03}", 2 * i + 1)).unwrap();
            let sample = |k| draw_u64(&ctl.seed, u64::from(i) * 8 + k);
            let slope = 1 + (sample(0_u64) % 40) as u16;
            let h = |d: f64| 4.5 + det::exp(4.3 - 0.004 * f64::from(slope) - 4.2 / (d + 1.));
            let Known::Is(water) = &mut row.water_mm_y else {
                unreachable!()
            };
            water.v = (sample(1) % 800) as f64 - 300.;
            let dbh = if j < 2 { 10. } else { 15. };
            let ba = PI / 576. * dbh * dbh * live.tpa.v * 2.;
            let mut stem = live.clone();
            stem.prev_dbh.as_mut().unwrap().v = dbh;
            stem.condition_ba.v = ba;
            let Known::Is(d) = &mut stem.dbh else {
                unreachable!()
            };
            d.v = dbh;
            let Known::Is(measured) = &mut stem.ht else {
                unreachable!()
            };
            measured.v = h(dbh);
            row.stems = vec![stem];
            let rate = if j < 2 { 2 } else { 8 };
            let n = if j % 2 == 0 {
                0
            } else {
                2 * rate + 2 * (i % 2) - 1
            };
            for _ in 0..n {
                let mut entry = entrant.clone();
                let Known::Is(measured) = &mut entry.ht else {
                    unreachable!()
                };
                measured.v = h(5.);
                entry.condition_ba.v = ba;
                row.stems.push(entry);
            }
            if i % 2 == 1 {
                row.stems.reverse();
            }
            let mut prior = previous(&row);
            prior.eco = Known::Unknown(UnknownWhy::Unrecorded);
            let cond = &mut prior.conditions[0].row;
            cond.slope_pct = Known::Is(slope);
            cond.aspect_deg = Known::Is((sample(2) % 360) as u16);
            cond.site_trees[0].ht.v = h(12.);
            let Known::Is(si) = &mut cond.si_ft else {
                unreachable!()
            };
            si.v = 50. + (sample(3) % 30) as f64;
            aligned.push(Baseline::bind(&row, prior).unwrap());
            train.pairs.push(row);
        }
    }
    let stored = FiaPairCorpus::from_p8(&train.to_p8().unwrap()).unwrap();
    let design = MfiaDesign::build(&stored, &held, &dates, &aligned).unwrap();
    assert_eq!(design.ingrowth().len(), 160);
    assert_eq!(
        design.ingrowth().iter().filter(|r| r.count == 0).count(),
        80
    );
    assert!(
        design
            .ingrowth()
            .iter()
            .all(|r| r.initial_loblolly == 1 && r.exposure_y == 2.5)
    );
    assert_eq!(design.heights().len(), 2 * 160 + 800);
    let estimate = design.fit_ingrowth(&ctl).unwrap();
    assert_eq!(estimate.selection().terms(), [Term::BasalArea]);
    for row in design.ingrowth() {
        let p = estimate
            .predict(&row.terms, ExposureYears(5.), ConditionShare(0.5))
            .unwrap();
        let observed = if row.terms.ba_ft2_ac < 10. { 2. } else { 8. };
        assert!((p.expected_subplot_count - observed).abs() < 1e-11);
        assert_eq!(p.dbh_in, 5.);
    }
    let heights = design.fit_height(&ctl).unwrap();
    for row in design.heights() {
        // The existing inventory import and the fitted equation share one diameter type.
        let predicted = heights.height_ft(&row.site, DbhIn(row.dbh_in)).unwrap();
        assert!((predicted - row.height_ft).abs() < 1e-10);
    }
    train.pairs.reverse();
    for row in &mut train.pairs {
        row.stems.reverse();
    }
    let again: Vec<_> = train
        .pairs
        .iter()
        .zip(stored.pairs.iter().zip(&aligned).rev())
        .map(|(row, (original, baseline))| {
            let old = baseline.previous_for(original).unwrap();
            let mut prior = previous(row);
            prior.eco = old.eco.clone();
            prior.conditions.clone_from(&old.conditions);
            Baseline::bind(row, prior).unwrap()
        })
        .collect();
    let replay = MfiaDesign::build(&train, &held, &dates, &again).unwrap();
    assert_eq!(replay, design);
    assert_eq!(replay.fit_ingrowth(&ctl).unwrap(), estimate);
    assert_eq!(replay.fit_height(&ctl).unwrap(), heights);
}
