//! The ingest workspace only builds protected inputs. No fitting code is linked.
#[path = "fixtures/fiapair/mod.rs"]
mod fixture;

use fforest_core::data_contract::{EcoUnitCode, FIA_UNIT_INCHES, FiaTreeStatus};
use fforest_core::refusal::REF_218;
use fforest_core::units::{Known, Ratio, UnknownWhy};
use fforest_ingest::compile::fiapair::{
    MfiaPanel, PlotBasis, StatePanel, StemStatus, prepare_mfia,
};
use fixture::{panels, qty, spec, test_key, weather};

fn panel(p: &[StatePanel]) -> MfiaPanel {
    prepare_mfia(p, &weather(), &spec(), &test_key()).unwrap()
}

#[test]
fn three_wire_files_are_unmodified_and_baselines_are_training_only() {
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
    assert_eq!(clean.publications.len(), 8);
    assert!(
        clean
            .publications
            .iter()
            .all(|d| d.published <= spec().train_as_of)
    );
    assert_eq!(clean.baselines.len(), 2);
    for (input, row) in clean.baselines.iter().zip(&clean.corpus.train.pairs) {
        let old = input.previous_for(row).unwrap();
        assert_eq!(old.year, row.prev_meas_year);
        assert_eq!(old.conditions[0].row.stdage_y, Known::Is(13));
        assert_eq!(old.initial_basis.len(), row.stems.len());
        for (basis, stem) in old.initial_basis.iter().zip(&row.stems) {
            assert_eq!(basis.is_none(), stem.status == FiaTreeStatus::Ingrowth);
        }
        assert_eq!(
            input
                .previous_for(&clean.corpus.holdout.pairs[0])
                .err()
                .unwrap()
                .code(),
            REF_218
        );
    }
}

#[test]
fn prior_features_survive_reclassification_and_stem_remapping() {
    let mut p = panels();
    let end = &mut p[1].visits[1];
    end.conditions[0].row.stdorgcd = 0;
    end.conditions[0].row.fortypcd = 999;
    end.conditions[0].row.slope_pct = Known::Is(71);
    end.conditions[0].row.condprop = Ratio::ONE;
    end.conditions[0].row.cond_id = 9;
    end.conditions[0].row.site_trees.clear();
    end.eco_unit = Known::Unknown(UnknownWhy::NoEvidence);
    for t in &mut end.stems {
        t.cond_id = 9;
    }
    let result = panel(&p);
    let row = &result.corpus.train.pairs[0];
    let baseline = result.baselines[0].previous_for(row).unwrap();
    assert_eq!(row.conds[0].fortypcd, 999);
    assert_eq!(baseline.conditions[0].row, p[1].visits[0].conditions[0].row);
    assert_eq!(baseline.eco, p[1].visits[0].eco_unit);
    assert_eq!(baseline.previous_by_current[&9], Some(1));
}

#[test]
fn mixed_plot_bases_follow_links_including_an_unmatched_tree() {
    let mut p = panels();
    let old = &mut p[0].visits[0];
    old.conditions[0]
        .sampled
        .insert(PlotBasis::Macroplot, Ratio::new(1, 4).unwrap());
    let mut tree = old.stems[0].clone();
    tree.tree_cn.push_str("-macro");
    tree.basis = PlotBasis::Macroplot;
    old.stems.push(tree);
    for _ in 0..2 {
        let result = panel(&p);
        let row = &result.corpus.train.pairs[1];
        let baseline = result.baselines[1].previous_for(row).unwrap();
        assert_eq!(
            baseline.initial_basis,
            [Some(PlotBasis::Subplot), Some(PlotBasis::Macroplot)]
        );
        assert_eq!(
            baseline.conditions[0].sampled[&PlotBasis::Macroplot],
            Ratio::new(1, 4).unwrap()
        );
        assert_eq!(row.stems[1].status, FiaTreeStatus::Unmatched);
        p[0].visits[0].stems.reverse();
    }
}

#[test]
fn split_descendants_retain_the_original_exposure() {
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

    let result = panel(&p);
    let row = &result.corpus.train.pairs[0];
    let baseline = result.baselines[0].previous_for(row).unwrap();
    assert_eq!(baseline.conditions.len(), 1);
    assert_eq!(baseline.previous_by_current[&1], Some(1));
    assert_eq!(baseline.previous_by_current[&2], Some(1));
    assert_eq!(
        baseline
            .initial_basis
            .iter()
            .filter(|x| x.is_none())
            .count(),
        2
    );
    assert_eq!(
        baseline.conditions[0].row.condprop,
        Ratio::new(1, 2).unwrap()
    );
}

#[test]
fn previous_identifier_residue_refuses_without_echo() {
    let mut p = panels();
    p[0].visits[0].eco_unit = Known::Is(EcoUnitCode(p[0].visits[1].plot_cn.clone()));
    let e = prepare_mfia(&p, &weather(), &spec(), &test_key())
        .err()
        .unwrap();
    assert_eq!(e.code(), REF_218);
    assert!(!format!("{e:?}").contains("fixture"));
}
