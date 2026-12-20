//! Exercise the model directly without a dependency on the quarantine workspace.
use fforest_core::data_contract::{CensoringRecord, DbhProtocol, SpeciesCode};
use fforest_core::data_contract::{
    EcoUnitCode, FiaHoldoutManifest, FiaPairCorpus, FiaPairRow, FiaTreeStatus,
};
use fforest_core::refusal::REF_113;
use fforest_core::refusal::{REF_218, REF_257, REF_717};
use fforest_core::units::UnknownWhy;
use fforest_core::units::{Known, Ratio};
use fforest_growth::fit::mfia::{
    Baseline, MfiaDesign, PlotBasis, PreviousCondition, PreviousVisit, Publication,
};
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
