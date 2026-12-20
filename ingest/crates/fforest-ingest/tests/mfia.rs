//! Exercise the in-memory link on invented state panels and compare the
//! independently published wire files, which must keep their original meaning.
#[path = "fixtures/fiapair/mod.rs"]
mod fixture;

use fforest_core::data_contract::{
    CensoringRecord, DbhProtocol, EcoUnitCode, FIA_UNIT_FEET, FIA_UNIT_INCHES, SpeciesCode,
};
use fforest_core::refusal::{REF_113, REF_218};
use fforest_core::units::{Known, Ratio, UnknownWhy};
use fforest_growth::fit::mfia::MfiaDesign;
use fforest_ingest::compile::daymet::DaymetCountyTable;
use fforest_ingest::compile::fiapair::{
    MfiaPanel, PlotBasis, StatePanel, StemStatus, prepare_mfia,
};
use fixture::{panels, qty, spec, test_key, weather};
use std::f64::consts::PI;

fn panel(p: &[StatePanel]) -> MfiaPanel {
    prepare_mfia(p, &weather(), &spec(), &test_key()).unwrap()
}
fn design(p: &[StatePanel]) -> MfiaDesign {
    panel(p).design
}

#[test]
fn mfia_population_filter() {
    let clean = panel(&panels());
    assert_eq!(
        clean.corpus.train.to_p8().unwrap(),
        include_bytes!("golden/fiapair/train.p8")
    );
    assert_eq!(
        clean.corpus.holdout.to_p8().unwrap(),
        include_bytes!("golden/fiapair/holdout.p8")
    );
    assert_eq!(
        clean.corpus.manifest.to_p8().unwrap(),
        include_bytes!("golden/fiapair/manifest.p8")
    );
    let model = clean.design;
    let stats = model.support();
    assert_eq!(
        (
            stats.previous_conditions,
            stats.eligible_conditions,
            stats.new_conditions
        ),
        (2, 2, 0)
    );
    assert_eq!(
        (
            stats.initial_all_species,
            stats.initial_loblolly,
            stats.missing_status
        ),
        (6, 6, 1)
    );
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
    assert_eq!(model.initial_range_in(), Some((6.0, 11.0)));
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

    // A current conversion changes the outcome record, never the predictors.
    let mut p = panels();
    let end = &mut p[1].visits[1];
    end.conditions[0].row.stdorgcd = 0;
    end.conditions[0].row.fortypcd = 999;
    end.conditions[0].row.slope_pct = Known::Is(71);
    end.conditions[0].row.si_ft = Known::Is(qty(124., FIA_UNIT_FEET));
    end.conditions[0].row.condprop = Ratio::ONE;
    end.conditions[0].row.site_trees.clear();
    end.eco_unit = Known::Unknown(UnknownWhy::NoEvidence);
    assert_eq!(design(&p), model);
}

#[test]
fn mfia_nonpositive_increments_kept() {
    let model = design(&panels());
    assert_eq!(
        model
            .growth()
            .map(|t| t.final_dbh_in.unwrap() - t.initial_dbh_in)
            .collect::<Vec<_>>(),
        [0.0, -0.5]
    );
    assert_eq!(model.support().nonpositive_increments, 2);
}

#[test]
fn mfia_term_definitions() {
    let mut p = panels();
    let old = &mut p[0].visits[0];
    old.conditions[0].row.slope_pct = Known::Is(20);
    old.conditions[0].row.aspect_deg = Known::Is(60);
    old.conditions[0]
        .sampled
        .insert(PlotBasis::Macroplot, Ratio::new(1, 4).unwrap());
    old.stems[0].tpa.v = 5.;
    old.stems[0].ht = Known::Is(qty(60., FIA_UNIT_FEET));
    // 20 large trees/acre at 90 ft and 40 tied trees at a weighted
    // height of (10*60 + 30*80)/40 = 75 ft. Top-40 mean = 82.5 ft.
    for (tag, diameter, height, tpa, basis) in [
        ("large", 15., 90., 5., PlotBasis::Macroplot),
        ("tie", 10., 80., 15., PlotBasis::Subplot),
    ] {
        let mut tree = old.stems[0].clone();
        tree.tree_cn.push_str(tag);
        tree.species = SpeciesCode(316);
        tree.dbh = Known::Is(qty(diameter, FIA_UNIT_INCHES));
        tree.ht = Known::Is(qty(height, FIA_UNIT_FEET));
        tree.tpa.v = tpa;
        tree.basis = basis;
        old.stems.push(tree);
    }
    let model = design(&p);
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
    assert_eq!(site.eco, Some(EcoUnitCode("231Ea".into())));
    p[0].visits[0].stems.reverse();
    assert_eq!(design(&p), model);

    // One missing top-tree height makes RELHT unknown. Do not reweight
    // the observed trees or remove this condition from ingrowth.
    p[0].visits[0].stems[1].ht = Known::Unknown(UnknownWhy::Unrecorded);
    let gap = design(&p);
    assert_eq!(gap.support().excluded_mortality, 1);
    assert_eq!(gap.support().excluded_growth, 1);
    assert_eq!(gap.ingrowth(), model.ingrowth());
}

#[test]
fn mfia_split_descendants_share_one_ingrowth_exposure() {
    let mut p = panels();
    let end = &mut p[1].visits[1];
    let mut split = end.conditions[0].clone();
    split.row.cond_id = 2;
    split.row.condprop = Ratio::new(1, 4).unwrap();
    end.conditions.push(split);
    let entrant = end
        .stems
        .iter_mut()
        .find(|s| s.status == StemStatus::Ingrowth)
        .unwrap();
    entrant.cond_id = 2;
    let mut extra = entrant.clone();
    extra.tree_cn.push_str("-another");
    extra.dbh = Known::Is(qty(9., FIA_UNIT_INCHES));
    end.stems.push(extra);
    // Assign the previously unmatched tree explicitly to the second child.
    // A split without that information must be refused.
    assert_eq!(
        prepare_mfia(&p, &weather(), &spec(), &test_key())
            .err()
            .unwrap()
            .code(),
        REF_218
    );
    let mut last = p[1].visits[0].stems.last().unwrap().clone();
    last.cond_id = 2;
    last.previous_tree_cn = Some(last.tree_cn.clone());
    last.tree_cn.push_str("-missing");
    last.status = StemStatus::Missing;
    p[1].visits[1].stems.push(last);
    let model = design(&p);
    assert_eq!(model.ingrowth().len(), 2);
    assert_eq!(model.ingrowth()[0].count, 2);
    assert_eq!(model.ingrowth()[0].exposure_y, 2.5);
    assert_eq!(model.median_entrant_dbh_in(), Some(7.));
    assert_eq!(model.support().missing_status, 1);
    assert_eq!(model.heights().iter().filter(|t| t.site_tree).count(), 2);
}

#[test]
fn mfia_new_and_nonplanted_conditions_have_no_training_outcomes() {
    let mut p = panels();
    let expected = design(&p);
    let old = &mut p[0].visits[0];
    let mut other = old.conditions[0].clone();
    other.row.stdorgcd = 0;
    other.row.cond_id = 2;
    old.conditions.push(other);
    let mut other_tree = old.stems[0].clone();
    other_tree.cond_id = 2;
    other_tree.tree_cn.push_str("-other");
    old.stems.push(other_tree.clone());
    let new = &mut p[0].visits[1];
    let mut child = new.conditions[0].clone();
    child.row.cond_id = 2;
    child.previous_id = Some(2);
    child
        .sampled
        .insert(PlotBasis::Subplot, Ratio::new(1, 4).unwrap());
    child.row.condprop = Ratio::new(1, 4).unwrap();
    new.conditions.push(child.clone());
    child.row.cond_id = 3;
    child.previous_id = None;
    new.conditions.push(child);
    other_tree.previous_tree_cn = Some(other_tree.tree_cn.clone());
    other_tree.tree_cn.push_str("-end");
    new.stems.push(other_tree.clone());
    other_tree.previous_tree_cn = None;
    other_tree.status = StemStatus::Ingrowth;
    other_tree.tree_cn.push_str("-new");
    other_tree.cond_id = 3;
    new.stems.push(other_tree);
    let model = design(&p);
    assert_eq!(model.support().previous_conditions, 3);
    assert_eq!(model.support().new_conditions, 1);
    assert_eq!(model.ingrowth(), expected.ingrowth());
    assert_eq!(model.mortality(), expected.mortality());
    assert_eq!(model.heights(), expected.heights());
}

#[test]
fn mfia_unknowns_stay_out_of_their_own_selection_rosters() {
    let mut p = panels();
    let prior = &mut p[0].visits[0];
    prior.eco_unit = Known::Unknown(UnknownWhy::NoCrosswalkRow);
    prior.conditions[0].row.slope_pct = Known::Is(0);
    prior.conditions[0].row.aspect_deg = Known::Unknown(UnknownWhy::Unrecorded);
    let flat = design(&p);
    let site = &flat.ingrowth()[1].terms.site;
    assert_eq!(site.eco, None);
    assert_eq!((site.slope_cos_aspect, site.slope_sin_aspect), (0., 0.));
    p[0].visits[0].stems[0].cr_pct = Known::Is(0);
    let gap = design(&p);
    assert_eq!(gap.growth().count(), 1);
    assert_eq!(gap.heights(), flat.heights());
    assert_eq!(gap.ingrowth(), flat.ingrowth());
    p[0].visits[0].conditions[0].row.si_ft = Known::Unknown(UnknownWhy::Unrecorded);
    let gap = design(&p);
    assert_eq!(gap.support().excluded_ingrowth_conditions, 1);
    assert_eq!(gap.heights(), flat.heights());
    p[0].visits[0].conditions[0].row.slope_pct = Known::Unknown(UnknownWhy::Unrecorded);
    let gap = design(&p);
    assert_eq!(gap.support().excluded_heights, 2);
    let empty = prepare_mfia(&p, &DaymetCountyTable::default(), &spec(), &test_key())
        .unwrap()
        .design;
    assert!(
        empty.heights().is_empty() && empty.mortality().is_empty() && empty.ingrowth().is_empty()
    );
    assert_eq!(empty.support().excluded_mortality, 5);
    assert_eq!(empty.support().missing_status, 1);
    assert_eq!(empty.support().excluded_growth, 2);
    assert_eq!(empty.support().excluded_ingrowth_conditions, 2);
    assert_eq!(empty.median_entrant_dbh_in(), None);
}

#[test]
fn mfia_rejects_unmapped_protocols_and_previous_identifier_residue() {
    let mut p = panels();
    p[0].visits[1].stems[0].protocol.dbh_protocol = DbhProtocol::BcBreastHeight1_3m;
    assert_eq!(
        prepare_mfia(&p, &weather(), &spec(), &test_key())
            .err()
            .unwrap()
            .code(),
        REF_113
    );
    let mut p = panels();
    p[0].visits[0].eco_unit = Known::Is(EcoUnitCode(p[0].visits[1].plot_cn.clone()));
    let e = prepare_mfia(&p, &weather(), &spec(), &test_key())
        .err()
        .unwrap();
    assert_eq!(e.code(), REF_218);
    assert!(!format!("{e:?}").contains("fixture"));
}

#[test]
fn mfia_held_outcomes_and_input_order_do_not_affect_any_model_roster() {
    let mut p = panels();
    let expected = design(&p);
    p[0].visits[5].conditions[0].row.fortypcd = 999;
    p[0].visits[5].stems[0].status = StemStatus::Removed { elapsed_y: None };
    p[0].visits[5].stems[0].ht = Known::Is(qty(4., FIA_UNIT_FEET));
    for state in &mut p {
        state.visits.reverse();
        state.evaluations.reverse();
        for visit in &mut state.visits {
            visit.conditions.reverse();
            visit.stems.reverse();
        }
    }
    p.reverse();
    assert_eq!(design(&p), expected);
}
