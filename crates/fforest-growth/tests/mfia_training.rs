//! Exercise the model directly without a dependency on the quarantine workspace.
use fforest_core::data_contract::{
    EcoUnitCode, FiaHoldoutManifest, FiaPairCorpus, FiaPairRow, FiaTreeStatus,
};
use fforest_core::refusal::{REF_218, REF_257, REF_717};
use fforest_core::units::{Known, Ratio};
use fforest_growth::fit::mfia::{
    Baseline, MfiaDesign, PlotBasis, PreviousCondition, PreviousVisit, Publication,
};
use std::collections::BTreeMap;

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
